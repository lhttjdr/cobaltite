"""Answers for the charts of 报表 beside those of ledger_more.py. Read only: the task files of the ledger as each hour of its git history
has them, and as they stand now. What was not written then is not made up: a count of those without an estimate goes with the hours."""
import collections, re, statistics, subprocess, threading, time

SINCE, FIRST = "2026-12-22", "2027-01-01"  # of the history; of the sprints
CATEGORY = dict(merged="done", done="done", dropped="dropped", running="doing", doing="doing", fix="doing", returned="doing", review="review", blocked="blocked", waiting="blocked")
CATEGORY.update({"ready-to-merge": "ready", "merge-queue": "ready"})  # all others are todo: planned, todo, open
STATES = ("todo", "doing", "review", "ready", "done", "dropped")
LOCK, KEPT = threading.Lock(), {}


def git(ledger, *words): return subprocess.run(["git", "-C", ledger, *words], capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=60).stdout


def number(s):
    try: return float(s.split()[0])
    except (ValueError, IndexError): return None


def tasks(ledger, commit):
    """{id: (category, estimate or None, share which is left, is high, its sprint)} of a commit; None: the files as they are now."""
    heads = {}
    words = ["-E", "-e", "^(id|state|estimate_h|progress|priority|sprint):"]
    for line in git(ledger, "grep", *(words + [commit] if commit else ["--untracked", *words]), "--", "tasks").splitlines():
        if commit: line = line.split(":", 1)[1]
        file, key, value = (line.split(":", 2) + ["", ""])[:3]
        heads.setdefault(file, {}).setdefault(key, value.split("#")[0].strip())
    found = {}
    for h in heads.values():
        if not h.get("id", "").startswith("T"): continue
        state = CATEGORY.get((h.get("state", "").split() or [""])[0], "todo")
        left = 0.0 if state in ("done", "dropped") else 1 - min(max(number(h.get("progress", "")) or 0, 0), 100) / 100
        found[h["id"]] = (state, number(h.get("estimate_h", "")), left, h.get("priority") == "high", h.get("sprint", "").strip("\"'"))
    return found


def history(ledger):
    """(time, tasks) of the last commit of each hour, and of now. A commit never changes, so each is read once."""
    hours = {}
    # A day without an hour is for git the present hour of that day, and the begin would move.
    for line in git(ledger, "log", "main", f"--since={SINCE} 00:00", "--format=%H %ct", "--", "tasks").splitlines():
        commit, at = line.split(); hours.setdefault(int(at) // 3600, (int(at), commit))
    out = []
    with LOCK:
        for _, (at, commit) in sorted(hours.items()):
            if commit not in KEPT: KEPT[commit] = tasks(ledger, commit)
            out.append((at, KEPT[commit]))
    return out + [(int(time.time()), tasks(ledger, None))]


def steps(points, take, unit):
    """What was left at each point, and what since the first one was added, done and left out: left = first + added - done - dropped.

    `take`: which tasks count. `unit`: what one counts, None when it is not known. A task which gets another estimate or comes under
    `take` later is added then, with less than nothing when it goes; the state alone makes it done or left out."""
    out, before, sums = [], None, [0.0, 0.0, 0.0]
    for _, now in points:
        whole = lambda t: (unit(t) or 0.0) if t and take(t) else 0.0
        part = lambda t: (t[2] if unit is hours_of else float(t[0] not in ("done", "dropped"))) if t else 0.0
        if before is not None:
            for id in now.keys() | before.keys():
                a, b = before.get(id), now.get(id)
                if a == b: continue
                rest_a, rest_b = whole(a) * part(a), whole(b) * part(b)
                # Its size changed, or it is new or gone; one which was over and is open again is work anew.
                grown = whole(b) if not a or not whole(a) else -rest_a if not whole(b) else (whole(b) - whole(a)) * part(a)
                over = rest_a + grown - rest_b
                if over < 0: grown -= over; over = 0.0
                sums[0] += grown
                sums[2 if b and b[0] == "dropped" else 1] += over
        out.append((sum(whole(t) * part(t) for t in now.values()), *sums)); before = now
    return out


hours_of, one = lambda t: t[1], lambda t: 1.0


def warm(ledger):
    """The first look at the history takes half a minute: begun before somebody asks."""
    if not WARM: WARM.append(threading.Thread(target=burn, args=(ledger,), daemon=True)); WARM[0].start()


WARM, ANSWER = [], {}


def goal(ledger, id):
    """`goal:` of the head of sprints/<day>.md, or the text below its heading of the goal."""
    try: text = open(f"{ledger}/sprints/{id}.md", encoding="utf8").read()
    except OSError: return None
    m = re.search(r"^goal:[ \t]*(\S.*)$", text, re.M) or re.search(r"^#+ *(?:Goal|目标)[^\n]*\n+([^#\n][^\n]*)", text, re.M)
    return m[1].strip().strip('"') if m else None


def sprint(ledger, points):
    """The sprint of today from 09:00 on, before that hour the one which comes; the field `sprint:` of a task names it by its day."""
    at = time.localtime(); nine = lambda n: int(time.mktime((at.tm_year, at.tm_mon, at.tm_mday + n, 9, 0, 0, 0, 0, -1)))
    begin = nine(0) if at.tm_hour >= 9 or time.strftime("%Y-%m-%d") <= FIRST else nine(-1)
    id = time.strftime("%Y-%m-%d", time.localtime(begin))
    has = lambda now: {i: t for i, t in now.items() if t[4] == id}
    chosen = next((set(m) for m in map(has, (p[1] for p in points)) if m), set())  # written a little after the begin
    out = []
    for n, (when, now) in enumerate(points):
        if n + 1 < len(points) and points[n + 1][0] <= begin or points[-1][0] < begin: continue
        mine = has(now) or {i: now[i] for i in chosen if i in now}
        out.append(dict(at=max(when, begin), count=sum(t[0] not in ("done", "dropped") for t in mine.values()), hours=round(sum((t[1] or 0) * t[2] for t in mine.values()), 2)))
    now = has(points[-1][1])
    return dict(id=id, begin=begin, end=nine(1) if begin == nine(0) else nine(0), goal=goal(ledger, id), issues=len(now), without_estimate=sum(t[1] is None for t in now.values()), points=out)


def burn(ledger):
    if ANSWER.get("until", 0) > time.time(): return dict(ANSWER["burn"])
    points = history(ledger); series = {}
    for name, take in (("all", lambda t: True), ("high", lambda t: t[3])):
        counts, hours = steps(points, take, one), steps(points, take, hours_of)
        row = lambda s: dict(zip(("left", "added", "done", "dropped"), (round(v, 2) for v in s)))
        series[name] = [dict(count=row(c), hours=row(h), states={s: sum(("todo" if t[0] == "blocked" else t[0]) == s and take(t) for t in now.values()) for s in STATES}) for (_, now), c, h in zip(points, counts, hours)]
    open_ = [t for t in points[-1][1].values() if t[0] not in ("done", "dropped")]
    answer = dict(points=[dict(at=p[0], all=a, high=h) for p, a, h in zip(points, series["all"], series["high"])],
                without_estimate=dict(all=sum(t[1] is None for t in open_), high=sum(t[1] is None and t[3] for t in open_)),
                sprint=sprint(ledger, points))
    ANSWER.update(burn=answer, until=time.time() + 60)
    return dict(answer)


def ages(ledger, data):
    """How long each open issue is in its state, and how long the finished ones of a week took from the begin of the work to the end."""
    points = history(ledger); first = points[0][0]; since, begun, over = {}, {}, {}
    for at, now in points:
        for id, t in now.items():
            if id not in since or since[id][0] != t[0]: since[id] = (t[0], at)
            if t[0] in ("doing", "review"): begun.setdefault(id, at); over.pop(id, None)
            elif t[0] == "done": over.setdefault(id, at)
    end = points[-1][0]
    took = sorted((over[i] - begun[i]) / 3600 for i in over if i in begun and end - over[i] < 7 * 86400 and over[i] > begun[i])
    items = []
    for id, t in points[-1][1].items():
        if t[0] in ("done", "dropped") or id not in data["issues"]: continue
        i = data["issues"][id]; task = next((x for x in i["tasks"] if x["state"] in ("doing", "review")), None)
        flag = i["flag"] or {}
        # The gates know of work which the file does not say yet.
        events = [e["at"] for x in data["extra"][id]["T"].values() for e in x["events"]]; start = min([x for x in (begun.get(id), min(events, default=None)) if x], default=None)
        # The board says in which state an issue is; the history only since when.
        state = "blocked" if i["flag"] else i["state"] if i["state"] in ("doing", "ready") else "todo"; seen, at = since[id]
        if state == "doing": at = start or at
        elif state == "ready" != seen: at = max(events, default=at)
        items.append(dict(id=id, title=i["title"], high=t[3], state=state, since=int(at), begun=start and int(start), at_least=at == first,
                          task=dict(id=task["id"], kind=task["kind"]["label"], state=task["state"], since=task["since"], held=bool(task["holder"])) if task else None,
                          reason=flag.get("reason") if state == "blocked" else None, waits=[w["item"] for w in flag.get("for", []) if w["item"]] if state == "blocked" else []))
    return dict(begin=first, items=items, took=dict(count=len(took), median=round(statistics.median(took), 1), most=round(took[min(len(took) - 1, int(len(took) * .85))], 1)) if len(took) > 4 else None)


# What a return speaks of, by words which stand in it. One can speak of several; what none of them finds is told as such.
CAUSES = [
    ("case", "漏了情形", r"cases? missed|\bmissed\b|rows? (is |are )?(missing|lacks?)|(missing|lacks?|without) (a |its |the )?rows?|no rows?\b|other places?|not looked at|not named|do(es)? not name|only (looks at|covers|names)"),
    ("test", "没有测试或没跑", r"no tests?\b|without (a |its |own )?tests?|tests? (is |are )?(missing|not run)|not run\b|not reached by|untested|not compiled|needs (the|its|a) .{0,20}\brun|\breds?\b"),
    ("claim", "说法没有依据", r"untrue|not true|false (words?|sentence|statement)|contradict|no page|not (on|in) (the|any) pages?|pages? (says?|tells?|gives?) otherwise|without (a )?(search|page|proof|measurement)|\bclaims?\b|does not (say|hold)|unproven"),
    ("wrong", "结果错了", r"wrong (result|answer|value|output|expectation|data|program)|regress|crash|panic|internal error|\bcorrupt|never ends|endless|loses|(gives|printed|prints) .{0,40}\b(instead|now)\b"),
    ("refused", "误拒合法程序", r"valid .{0,60}(refused|stops?\b)|refus\w+ .{0,40}\bvalid|refus\w+ (is |are )?too wide|certain results? refused"),
    ("silent", "没有告诉用户", r"\bsilent(ly)?\b|not told|untold|nothing (says|tells|is told)|without a word|says nothing|message (is |are )?(untrue|wrong|missing)"),
    ("docs", "文档没有同步", r"\bguide\b|\bzh\b|\bja\b|\bdocs?\b|Affected|compatib|README|inventory"),
]


def returns(ledger, data, templates):
    """Verdicts of the reviews in gates.tsv: how many tasks passed the first one, and what the returns speak of."""
    labels = {k["key"]: k["label"] for t in templates.values() for k in t["step"]}
    kinds, days, seen, items = {}, {}, set(), []
    causes = collections.Counter(); begin = None
    for line in open(ledger + "/gates.tsv", encoding="utf8"):
        c = line.rstrip("\n").split("\t") + [""] * 3
        if not c[0].startswith("20"): continue
        at = int(time.mktime(time.strptime(c[0][:16], "%Y-%m-%d %H:%M"))); begin = begin or at
        if c[2] not in ("pass", "return"): continue
        kind = "unit" if c[3] == "test" else c[3]
        k = kinds.setdefault(kind, dict(id=kind, label=labels.get(kind, kind), reviewed=0, first=0, returned=0)); d = days.setdefault(c[0][:10], dict(day=c[0][:10], reviewed=0, first=0, returned=0))
        if (c[1], kind) not in seen:
            seen.add((c[1], kind))
            for x in (k, d): x["reviewed"] += 1; x["first"] += c[2] == "pass"
        if c[2] != "return": continue
        k["returned"] += 1; d["returned"] += 1
        found = [id for id, _, words in CAUSES if re.search(words, c[5], re.I)]; causes.update(found)
        i = data["issues"].get(c[1])
        task = next((t["id"] for t in i["tasks"] if t["kind"]["id"] == kind), None) if i else None
        items.append(dict(at=at, issue=c[1], task=task, title=i["title"] if i else None, kind=kind, causes=found, text=c[5][:400]))
    order = {k: n for n, k in enumerate(labels)}
    return dict(begin=begin, kinds=sorted(kinds.values(), key=lambda k: order.get(k["id"], 99)), days=list(days.values()), causes=[dict(id=i, label=l, count=causes[i]) for i, l, _ in CAUSES],
                unnamed=sum(not i["causes"] for i in items), items=items[::-1])


def estimates(ledger, data, roles):
    """Estimate and hours worked of the finished issues, for which both stand in their files."""
    heads = {}
    for line in git(ledger, "grep", "--untracked", "-E", "-e", "^(id|owner|size|actual_min):", "--", "tasks").splitlines():
        file, key, value = (line.split(":", 2) + ["", ""])[:3]; heads.setdefault(file, {}).setdefault(key, value.split("#")[0].strip())
    points = history(ledger); over = {}
    for at, now in points:
        for id, t in now.items():
            if t[0] == "done": over.setdefault(id, at)
            else: over.pop(id, None)
    now, items, without = points[-1][1], [], dict(estimate=0, worked=0)
    for h in heads.values():
        t = now.get(h.get("id"))
        if not t or t[0] != "done": continue
        worked = (number(h.get("actual_min", "")) or 0) / 60
        if not worked: without["worked"] += 1; continue
        if not t[1]: without["estimate"] += 1; continue
        role = re.match(r"[\w-]*", h.get("owner", ""))[0]; i = data["issues"].get(h["id"])
        items.append(dict(id=h["id"], title=i["title"] if i else None, role=dict(id=role, label=roles[role]) if role in roles else None, size=h.get("size") or None, estimate=t[1], worked=round(worked, 2), over=over[h["id"]]))
    return dict(items=sorted(items, key=lambda i: (-i["over"], i["id"])), finished=sum(t[0] == "done" for t in now.values()), without_estimate=without["estimate"], without_hours=without["worked"], begin=points[0][0])


def load(ledger, data, templates, roles, waits):
    """Who is at what, what waits for whom, and where the issues waited longest within a day. `waits`: (asked, began or None) of the test runs."""
    now = int(time.time()); since = now - 86400
    owners = {}
    for line in git(ledger, "grep", "--untracked", "-h", "-E", "-e", "^(id|owner):", "--", "tasks/T*.md").splitlines():
        key, value = line.split(":", 1)
        if key == "id": id = value.strip()
        elif id not in owners: owners[id] = re.match(r"[\w-]*", value.strip())[0]
    by = {}; role = lambda r: by.setdefault(r, dict(id=r, label=roles.get(r, r), at_work=[], write=0, write_high=0, review=[]))
    hours = collections.Counter(); there = collections.Counter()
    inside = lambda a, b: max(0, min(b, now) - max(a, since)) / 3600
    for id, i in data["issues"].items():
        x = data["extra"].get(id); steps = {s["key"]: s for s in templates[i["type"]]["step"]} if x else {}
        for t in i["tasks"] if x else []:
            s = steps.get(t["kind"]["id"]); reviewer = (s or {}).get("reviewer") or []; handed = None
            for e in x["T"][t["kind"]["id"]]["events"]:
                if e["verb"] == "submit": handed = handed or e["at"]
                elif handed and reviewer: hours[f"review:{reviewer[0]}"] += inside(handed, e["at"]); handed = None
            if t["state"] == "review" and handed and reviewer: hours[f"review:{reviewer[0]}"] += inside(handed, now); there[f"review:{reviewer[0]}"] += 1
        if id not in data["open"]: continue
        for t in i["tasks"]:
            s = steps.get(t["kind"]["id"], {}); ref = dict(id=t["id"], title=i["title"], kind=t["kind"]["label"], since=t["since"] and int(t["since"]))
            if t["holder"]: role(t["holder"]["role"])["at_work"].append(ref)
            elif t["state"] == "review" and s.get("reviewer"): role(s["reviewer"][0])["review"].append(ref)
        turn = next((t for t in i["tasks"] if t["state"] in ("todo", "doing", "review")), None)
        if not turn or turn["holder"] or turn["state"] == "review" or i["flag"] or i["type"] == "delivery": continue
        authors = steps.get(turn["kind"]["id"], {}).get("author") or []
        mine = role(authors[0] if len(authors) == 1 or turn["kind"]["id"] in ("study", "design") else owners.get(id) if owners.get(id) in authors else ""); mine["write"] += 1; mine["write_high"] += i["priority"] == "high"
    ready = {}
    for at, issues in history(ledger):
        for id, t in issues.items():
            if t[0] == "ready": ready.setdefault(id, at)
            elif id in ready: hours["push"] += inside(ready.pop(id), at)
    for at in ready.values(): hours["push"] += inside(at, now); there["push"] += 1
    for asked, began in waits: hours["machine"] += inside(asked, began or now); there["machine"] += began is None
    for id in data["open"]:
        flag = data["issues"][id]["flag"]
        if flag and (flag["reason"] or "").startswith("等您") and flag["since"]: hours["user"] += inside(flag["since"], now); there["user"] += 1
    label = lambda k: dict(push="推送", machine="测试机", user="您的回答").get(k) or roles.get(k[7:], k[7:])
    stations = [dict(id=k, label=label(k), hours=round(hours[k], 1), now=there[k]) for k in {*hours, *there, "push", "machine", "user"}]
    if "" in by: by[""]["label"] = "没有定角色"
    for r in by.values(): r["review"].sort(key=lambda t: t["since"] or 0); r["at_work"].sort(key=lambda t: t["since"] or 0)
    order = {r: n for n, r in enumerate(roles)}
    return dict(roles=sorted(by.values(), key=lambda r: order.get(r["id"], 99)), stations=sorted(stations, key=lambda s: (-s["hours"], s["id"])), since=since)


def path(ledger, data):
    """The open issues of high priority and those for which they wait, with the earliest begin and end of each and what it can be late.

    As network.js: an issue begins when all before it have ended, `waits` (depends) and `after` (the same files) alike; nobody waits for
    machines or people. One in review with all of its work done has nothing left."""
    links = {}
    for line in git(ledger, "grep", "--untracked", "-E", "-e", "^(id|depends|after):", "--", "tasks/T*.md").splitlines():
        file, key, value = (line.split(":", 2) + ["", ""])[:3]; links.setdefault(file, {}).setdefault(key, value.split("#")[0].strip())
    links = {h["id"]: [list(dict.fromkeys(re.findall(r"T\d{4}", h.get(k, "")))) for k in ("depends", "after")] for h in links.values() if h.get("id")}
    open_ = {id: t for id, t in history(ledger)[-1][1].items() if t[0] not in ("done", "dropped") and id in data["issues"]}
    nodes = {}
    def take(id):
        if id in nodes or id not in open_: return
        waits, after = links.get(id, [[], []]); t = open_[id]; waits = [d for d in waits if d in open_ and d != id]
        nodes[id] = dict(id=id, title=data["issues"][id]["title"], high=t[3], state=data["issues"][id]["state"], blocked=bool(data["issues"][id]["flag"]), left=(t[1] or 0) * t[2], without_estimate=t[1] is None,
                         waits=waits, after=[d for d in after if d in open_ and d not in waits and d != id])
        for d in nodes[id]["waits"] + nodes[id]["after"]: take(d)
    for id in sorted(open_):
        if open_[id][3]: take(id)
    before = lambda n: n["waits"] + n["after"]
    order, seen, circle = [], {}, []
    def visit(id, way):
        if seen.get(id) == 2: return True
        if seen.get(id) == 1: circle.extend(way[way.index(id):]); return False
        seen[id] = 1
        if not all(visit(d, way + [id]) for d in before(nodes[id])): return False
        seen[id] = 2; order.append(nodes[id]); return True
    if not all(visit(id, []) for id in sorted(nodes)): return dict(items=[], hours=None, left=0, circle=circle)
    for n in order:
        n["begin"] = max([nodes[d]["end"] for d in before(n)], default=0); n["end"] = n["begin"] + n["left"]; n["level"] = max([nodes[d]["level"] + 1 for d in before(n)], default=0)
    end = max([n["end"] for n in order], default=0); late = {n["id"]: end for n in order}
    for n in reversed(order):
        for d in before(n): late[d] = min(late[d], late[n["id"]] - n["left"])
    for n in order: n["slack"] = late[n["id"]] - n["end"]; n["critical"] = n["slack"] < 0.005; n.update({k: round(n[k], 2) + 0.0 for k in ("left", "begin", "end", "slack")})
    return dict(items=sorted(order, key=lambda n: (n["slack"], n["begin"], n["id"])), hours=round(end, 2), left=round(sum(n["left"] for n in order), 2), circle=[])


def wbs(ledger, data):
    """The tree of wbs.md, section 3, with the issues as they stand now: subsystem, area, issue, and what was cut from an issue."""
    try: text = open(ledger + "/wbs.md", encoding="utf8").read()
    except OSError: text = ""
    made = re.search(r"\d{4}-\d\d-\d\d \d\d:\d\d", text.split("\n", 1)[0]); part = re.search(r"^## 3\..*?\n(.*?)(?=^## |\Z)", text, re.S | re.M)
    groups, of, here = [], {}, None
    for line in (part[1] if part else "").split("\n"):
        if m := re.match(r"###+ ([A-Z](?:\.\d+)*)\.? (.+)", line):
            here = m[1]; groups.append(dict(id=here, title=m[2].strip(), parent=here.rpartition(".")[0] or None))
        elif here and (m := re.match(r"\| (T\d{4}) \|", line)): of.setdefault(m[1], here)
    points = history(ledger)[-1][1]; items = []; ends = collections.Counter()
    for id, g in of.items():
        t = points.get(id); ends[g, bool(t) and t[0] in ("done", "dropped")] += 1
    for id in data["open"]:
        i = data["issues"][id]; t = points.get(id)
        if i["type"] == "delivery" or not t: continue
        parent = data["extra"][id]["parent"]
        items.append(dict(id=id, title=i["title"], group=of.get(id), parent=parent if parent in data["open"] else None, state=i["state"], blocked=bool(i["flag"]), high=t[3], estimate=t[1], left=round((t[1] or 0) * t[2], 2) if t[1] is not None else None,
                          tasks=[dict(id=x["id"], kind=x["kind"]["label"], state=x["state"]) for x in i["tasks"]]))
    for g in groups: g["listed"] = ends[g["id"], True] + ends[g["id"], False]; g["finished"] = ends[g["id"], True]
    return dict(made=int(time.mktime(time.strptime(made[0], "%Y-%m-%d %H:%M"))) if made else None, groups=groups, items=sorted(items, key=lambda i: i["id"]))
