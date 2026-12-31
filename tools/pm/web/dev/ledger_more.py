"""Answers for the pages 测试机, 成本, 时间线 and 首页 beside those of ledger.py, until the service gives them.

Read only: machines.db (reports of the machines each minute, runs, problems), the usage files of the agents, the ledger. What is not
recorded is null, never 0. No machine is started, ended or asked here, and no command of a run is given out: it can hold anything."""
import collections, glob, json, os, re, sqlite3, time, tomllib
from datetime import datetime
from urllib.parse import parse_qs, urlsplit
import ledger_charts

HOME = os.path.expanduser("~/.cobaltite")
LIMITS = tomllib.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../machines.toml"), "rb"))
PLACES = {s["cores"]: s["places"] for s in LIMITS["size"]}
COUNTS = ("input", "output", "cache_read", "cache_write")
day_of = lambda at: time.strftime("%Y-%m-%d", time.localtime(at))
midnight = lambda day: int(time.mktime(time.strptime(day, "%Y-%m-%d")))
next_day = lambda day: midnight(day_of(midnight(day) + 36 * 3600))


def rows(sql, *values):
    db = sqlite3.connect(f"file:{HOME}/pm/machines.db?mode=ro", uri=True, timeout=5)
    db.row_factory = sqlite3.Row
    try: return [dict(r) for r in db.execute(sql, values)]
    finally: db.close()


def what(command, delivery):
    """What a run does, by its command, in words which are safe to show."""
    if "pool-merge" in command or delivery and "COBALTITE_GOLDEN=full" in command: return "整批测试"
    if "precheck.sh" in command: return "提交前检查"
    tests = list(dict.fromkeys(re.findall(r"--test[ =]([\w-]+)", command)))
    if tests: return "测试 " + "、".join(tests[:2]) + (f" 等 {len(tests)} 组" if len(tests) > 2 else "")
    crates = list(dict.fromkeys(re.findall(r"cargo test\b[^;&|\n]*? -p ([\w-]+)", command)))
    if crates: return "测试 " + "、".join(crates[:2])
    if "cargo test" in command: return "测试"
    if "cargo check" in command: return "检查编译"
    if "cargo build" in command: return "编译并试跑"
    return "脚本"


def of(task, name, worktree):
    """To what a run belongs: an issue, a delivery, else the name it gave itself."""
    if task: return task
    m = re.search(r"/koopa-rs-(b\d+)$", worktree or "")
    return m[1].upper() if m else re.sub(r"^koopa-rs-", "", os.path.basename(worktree or "")) or name


def titled(id, issues):
    return dict(id=id, issue=id if id in issues else None, title=issues[id]["title"] if id in issues and id[0] == "T" else None)


def run(r, issues):
    id = of(r["task"], r["name"], r["worktree"])
    return dict(titled(id, issues), request=r["request"], what=what(r["command"], id[0] == "B"), machine=r["machine"], asked=r["asked"], began=r["began"], ended=r["ended"], exit_code=r["exit_code"], lost=r["gone"] is not None)


def held():
    try: lines = [l.split() for l in open(HOME + "/ec2/reserved", encoding="utf8") if not l.startswith("#")]
    except OSError: return {}
    return {w[0]: w[1] for w in lines if len(w) > 1}


def spent():
    """USD of each day: the highest which was reported on it."""
    return {r["day"]: r["usd"] for r in rows("select date(at, 'unixepoch', 'localtime') as day, max(json_extract(body, '$.spent')) as usd from report group by 1") if r["usd"] is not None}


def pool(issues):
    now, today = int(time.time()), midnight(day_of(time.time()))
    reports = [(r["at"], json.loads(r["body"])) for r in rows("select at, body from report where at > ? order by at", now - 7200)]
    last_at, last = reports[-1] if reports else (None, dict(machines=[], spent=None))
    known = held()
    runs = rows("select * from test_run where asked > ? or ended is null order by asked", min(today, now - 3600) - 6 * 3600)
    open_ = [r for r in runs if r["ended"] is None and r["gone"] is None]
    machines = []
    for m in last["machines"]:
        mine = [r for r in open_ if r["machine"] == m["id"] and r["began"]]
        most = 3 * m["size"]
        machines.append(dict(id=m["id"], cores=m["size"], state=m["state"], since=m["since"], until=m["since"] + LIMITS["life"] * 60, answers=m["answers"], processor=m.get("processor"), load=m.get("load"), most=most, places=PLACES.get(m["size"]),
                             memory_free_gb=m.get("memory_free_gb"), disk_percent=m.get("disk_percent"), held=known.get(m["id"]), runs=[run(r, issues) for r in mine],
                             history=[[at, x["load"]] for at, b in reports for x in b["machines"] if x["id"] == m["id"] and x.get("load") is not None]))
    total = collections.OrderedDict()
    for r in runs:
        end = r["ended"] or (now if r["gone"] is None else None)
        if not r["began"] or not end or not r["machine"] or end <= today: continue
        t = total.setdefault(r["machine"], [0, 0]); t[0] += 1; t[1] += (end - max(r["began"], today)) / 3600
    recent = [run(r, issues) for r in runs if r["began"] and max(r["ended"] or 0, r["began"]) > now - 3600 and r["ended"]]
    return dict(reported=last_at, from_=now - 7200, spent=last.get("spent"), limit=LIMITS["day"], most=LIMITS["most"], hours=LIMITS["life"] / 60, machines=machines,
                queue=[run(r, issues) for r in open_ if not r["began"]], problems=rows("select number, kind, of, since from problem where over is null order by since"),
                recent=sorted(recent, key=lambda r: -r["ended"])[:30], ended=len(recent), today=[dict(machine=k, runs=v[0], hours=round(v[1], 2)) for k, v in sorted(total.items(), key=lambda x: -x[1][1])])


USED = {}


def used():
    """The usage files, each read again only when it changed: (head, {day: [input, output, cache_read, cache_write, tool uses, answers with an unknown count]})."""
    for f in glob.glob(HOME + "/pm/usage/*.jsonl"):
        at = os.path.getmtime(f)
        if f in USED and USED[f][0] == at: continue
        try:
            with open(f, encoding="utf8") as lines: first, *rest = map(json.loads, lines)
        except (OSError, ValueError): continue
        by = {}
        for a in rest:
            if not a.get("at"): continue
            n = by.setdefault(day_of(datetime.fromisoformat(a["at"].replace("Z", "+00:00")).timestamp()), [0] * 6)
            for i, k in enumerate((*COUNTS, "tool_uses")):
                if isinstance(a.get(k), int): n[i] += a[k]
                elif k in COUNTS: n[5] += 1
        USED[f] = (at, first, by)
    return [(h, by) for _, h, by in USED.values()]


def run_hours(day):
    """Hours of runs on a day by what they belong to, as cost.py: one without an end counts only while it can still run."""
    a, b, now, by = midnight(day), next_day(day), time.time(), collections.Counter()
    for r in rows("select task, name, worktree, began, ended, gone from test_run where began < ? and (ended > ? or ended is null)", b, a):
        end = r["ended"] or (now if r["gone"] is None and now - r["began"] < 4 * 3600 else None)
        if end and min(end, b) > max(r["began"], a): by[of(r["task"], r["name"], r["worktree"])] += (min(end, b) - max(r["began"], a)) / 3600
    return by


def cost(day, issues, roles):
    use, money, today = used(), spent(), day_of(time.time())
    out = collections.Counter()
    for _, by in use:
        for d, n in by.items(): out[d] += n[1]
    days = sorted(set(out) | set(money) | {today})
    if day not in days: day = today
    hours = run_hours(day); all_ = sum(hours.values()); usd = money.get(day)
    items, by_role, total, agents, unknown, pm = {}, {}, [0] * 5, 0, 0, False
    for h, by in use:
        n = by.get(day)
        if not n or not any(n): continue
        role = h.get("role") or "unknown"; unknown += n[5]; agents += role not in ("pm", "session"); pm |= role == "pm"
        r = by_role.setdefault(role, dict(id=role, label=roles.get(role), agents=0, output=0, cache_read=0, tool_uses=0))
        for k, v in dict(agents=1, output=n[1], cache_read=n[2], tool_uses=n[4]).items(): r[k] += v
        for i in range(5): total[i] += n[i]
        names = [role] if role in ("pm", "session") else h.get("tasks") or [""]
        for t in names:
            x = items.setdefault(t, [0, 0, 0])
            for i, k in enumerate((1, 2, 4)): x[i] += n[k] / len(names)
    rows_ = [dict(titled(i, issues), hours=round(hours[i], 2) if i in hours else None, usd=round(usd * hours[i] / all_, 3) if usd is not None and i in hours else None,
                  **{k: round(items[i][n]) if i in items else None for n, k in enumerate(("output", "cache_read", "tool_uses"))}) for i in set(items) | set(hours)]
    rows_.sort(key=lambda r: -((r["hours"] or 0) / (all_ or 1) + (r["output"] or 0) / (total[1] or 1)))
    return dict(day=day, today=day == today, days=[dict(day=d, usd=money.get(d), output=out.get(d)) for d in days], limit=LIMITS["day"], usd=usd, hours=round(all_, 1) if hours else None, agents=agents,
                **dict(zip((*COUNTS, "tool_uses"), total)), unknown=unknown, pm=pm, items=rows_, roles=sorted(by_role.values(), key=lambda r: -r["output"]))


def cells(line): return [c.strip().strip("*") for c in line.strip().strip("|").split("|")]


def forecast(ledger, issues):
    """The tables of network.md: hours from the time in its first line, when nobody waits for machines or people."""
    try: text = open(ledger + "/network.md", encoding="utf8").read()
    except OSError: return None
    made = re.search(r"\d{4}-\d\d-\d\d \d\d:\d\d", text.split("\n", 1)[0])
    if not made: return None
    hours, found, names = (lambda s: float(re.match(r"[\d.]+", s)[0])), {}, []
    for l in text.split("\n"):
        if not l.startswith("|"): names = []; continue
        c = cells(l)
        if "最早开始" in c: names = c; continue
        r = dict(zip(names, c)); m = re.match(r"\[(T\d{4})\]", c[0])
        if not m or "最早开始" not in r: continue
        try: found[m[1]] = dict(id=m[1], title=issues[m[1]]["title"] if m[1] in issues else r["名称"], state=r["状态"], hours=hours(r["剩余"]), begin=hours(r["最早开始"]), end=hours(r["最早完成"]), slack=hours(r["余量"]), waits=re.findall(r"T\d{4}", r.get("等待", "")))
        except (TypeError, KeyError): continue
    return dict(at=int(time.mktime(time.strptime(made[0], "%Y-%m-%d %H:%M"))), items=sorted(found.values(), key=lambda r: (r["slack"] > 0, r["begin"], r["end"], r["id"])))


WORK = re.compile(r"- (\d{4}-\d\d-\d\d \d\d:\d\d) → (\d{4}-\d\d-\d\d )?(\d\d:\d\d) ?(.*)")
moment = lambda s: int(time.mktime(time.strptime(s, "%Y-%m-%d %H:%M")))


def past(d, templates, roles):
    """What is recorded of each issue which was begun: work by the lines under "## Time", reviews by the gates."""
    out = []
    for id in d["open"]:
        i, x = d["issues"][id], d["extra"][id]
        steps = {s["key"]: s for s in templates[i["type"]]["step"]}
        bars = {t["kind"]["id"]: [] for t in i["tasks"]}
        text = "\n".join(s["text"] for s in x["sections"] if s["name"] == "Time")
        for m in WORK.finditer(text):
            a, b = moment(m[1]), moment((m[2] or m[1][:11]) + m[3])
            role = next((r for r in re.findall(r"[a-z]+(?:-[a-z]+)+", m[4].replace(" engineer", "-engineer")) if r in roles), None)
            mine = [k for k in bars if role in steps[k].get("author", [])] if not any(role in s.get("reviewer", []) for s in steps.values()) else []
            named = [k for k in mine if re.search(rf"\b{k}\b", m[4])]
            passed = lambda k: max([e["at"] for e in x["T"][k]["events"] if e["verb"] == "pass"], default=None)
            k = next(iter(named or [k for k in mine if passed(k) is None or passed(k) >= a] or mine), None)
            if k and b > a: bars[k].append(dict(what="work", **{"from": a, "to": b}))
        tasks = []
        for t in i["tasks"]:
            k = t["kind"]["id"]; since = None; events = x["T"][k]["events"]
            for e in events:
                if e["verb"] == "submit": since = since or int(e["at"])
                elif since: bars[k].append(dict(what="review", **{"from": since, "to": int(e["at"])})); since = None
            if since and t["state"] == "review": bars[k].append(dict(what="review", **{"from": since, "to": None}))
            if t["state"] == "doing" and (t["holder"] or i["type"] == "delivery") and t["since"]: bars[k].append(dict(what="work", **{"from": int(t["since"]), "to": None}))
            tasks.append(dict(id=t["id"], kind=t["kind"]["label"], state=t["state"], bars=sorted(bars[k], key=lambda b: b["from"]), returns=[int(e["at"]) for e in events if e["verb"] == "return"], passed=next((int(e["at"]) for e in reversed(events) if e["verb"] == "pass"), t["since"] and int(t["since"])) if t["state"] == "done" else None))
        times = [b["from"] for t in tasks for b in t["bars"]] + [v for t in tasks for v in t["returns"] + [t["passed"]] if v]
        if not times: continue
        over = i["state"] in ("ready", "done"); ends = [b["to"] for t in tasks for b in t["bars"] if b["to"]] + times
        out.append(dict(id=id, title=i["title"], state="done" if over else i["state"], blocked=bool(i["flag"]), at_work=any(b["to"] is None for t in tasks for b in t["bars"]), begin=min(times), last=max(ends), over=over, tasks=tasks))
    return sorted(out, key=lambda r: (r["over"], not r["at_work"], r["begin"]))


def answer(url, data, base, roles, ledger, templates):
    ledger_charts.warm(ledger)
    u = urlsplit(url); q = {k: v[0] for k, v in parse_qs(u.query).items()}
    if u.path == "/api/pool": found = pool(data()[0]["issues"])
    elif u.path == "/api/cost": found = cost(q.get("day"), data()[0]["issues"], roles)
    elif u.path == "/api/time": found = dict(issues=past(data()[0], templates, roles), forecast=forecast(ledger, data()[0]["issues"]))
    elif u.path == "/api/ages": found = ledger_charts.ages(ledger, data()[0])
    elif u.path == "/api/returns": found = ledger_charts.returns(ledger, data()[0], templates)
    elif u.path == "/api/estimates": found = ledger_charts.estimates(ledger, data()[0], roles)
    elif u.path == "/api/load": found = ledger_charts.load(ledger, data()[0], templates, roles, [(r["asked"], r["began"]) for r in rows("select asked, began from test_run where (began > ? or began is null and ended is null and gone is null)", time.time() - 86400)])
    elif u.path == "/api/path": found = ledger_charts.path(ledger, data()[0])
    elif u.path == "/api/wbs": found = ledger_charts.wbs(ledger, data()[0])
    elif u.path == "/api/burn": found = ledger_charts.burn(ledger)
    else: return None
    found["from"] = found.pop("from_", None)
    d, change = data()
    return dict(found, head=dict(change=change, mode="mirror", read_at=int(time.time()), workflow=0, workflow_fault=None, notices=[]))
