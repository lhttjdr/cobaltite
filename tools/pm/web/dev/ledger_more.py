"""Answers for the pages 测试机, 成本, 时间线 and 首页 beside those of ledger.py, until the service gives them.

Read only: machines.db (reports of the machines each minute, runs, problems), the usage files of the agents, the ledger. What is not
recorded is null, never 0. No machine is started, ended or asked here, and no command of a run is given out: it can hold anything."""
import collections, glob, json, os, re, sqlite3, time, tomllib
from datetime import datetime
from urllib.parse import parse_qs, urlsplit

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


def answer(url, data, base, roles, ledger):
    u = urlsplit(url); q = {k: v[0] for k, v in parse_qs(u.query).items()}
    if u.path == "/api/pool": found = pool(data()[0]["issues"])
    else: return None
    found["from"] = found.pop("from_", None)
    d, change = data()
    return dict(found, head=dict(change=change, mode="mirror", read_at=int(time.time()), workflow=0, workflow_fault=None, notices=[]))
