#!/usr/bin/env python3
"""ledger.py [--port 8771] [--ledger <folder>]: a development server for the screens, until the service answers DESIGN.md 7.6 itself.

It answers the reading requests from the files of the ledger by the rules of 11.1, anew when a file changed, and serves dist/.
It writes nothing and refuses every request but GET. It goes when /api/board of the service is there."""
import argparse, calendar, collections, glob, json, os, re, subprocess, threading, time, tomllib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, unquote
from files import Files
from knowledge import Knowledge
import ledger_more

HERE = os.path.dirname(os.path.abspath(__file__))
PM = os.path.dirname(os.path.dirname(HERE))
ap = argparse.ArgumentParser()
ap.add_argument("--port", type=int, default=8771)
ap.add_argument("--ledger", default=os.path.expanduser("~/Workspaces/koopa-rs/.claude/ledger"))
ap.add_argument("--workflow", default=next((f for f in (PM + "/workflow.toml", os.path.expanduser("~/Workspaces/koopa-rs-t1297-board/tools/pm/workflow.toml")) if os.path.exists(f)), None))
A = ap.parse_args()
USAGE = os.path.expanduser("~/.cobaltite/pm/usage")
TYPES = {t["name"]: t for t in (tomllib.load(open(f, "rb")) for f in glob.glob(PM + "/templates/*.toml"))}
for t in TYPES.values(): t["step"] = t.get("task") or t.get("step")  # [[step]] was the word before [[task]]
ROLES = {k: v["label"] for k, v in tomllib.load(open(PM + "/roles.toml", "rb"))["role"].items()}
EPICS = tomllib.load(open(PM + "/epics.toml", "rb"))
EPIC = {i: next(dict(id=e["id"], label=e["label"]) for e in EPICS["epic"] if e["id"] == k) for i, k in EPICS["issues"].items()}
FIRST_SPRINT = "2027-01-01"
local = lambda s: time.mktime(time.strptime(s[:16], "%Y-%m-%d %H:%M"))
utc = lambda s: calendar.timegm(time.strptime(s[:19], "%Y-%m-%dT%H:%M:%S"))
front = lambda s, k: (re.search(rf"^{k}:[ \t]*(.*)$", s, re.M) or [0, ""])[1].strip().strip('"').replace('\\"', '"')


def number(s):
    m = re.match(r"[\d.]+", s)
    return float(m[0]) if m else None


def points():
    try: out = subprocess.run(["python3", "-I", A.ledger + "/score.py", "2000"], capture_output=True, text=True, timeout=20).stdout
    except Exception: return {}
    return {m[2]: int(m[1]) for m in re.finditer(r"^\s*-?\d+\s+(\d+)\^?\s+\w+\s+(T\d{4})", out, re.M)}


def agents():
    """Who works at what: heads of the usage files; alive by the last write of the transcript."""
    by, now = collections.defaultdict(list), time.time()
    for f in glob.glob(USAGE + "/*.jsonl"):
        if now - os.path.getmtime(f) > 3 * 86400: continue
        try: h = json.loads(open(f, encoding="utf8").readline())
        except ValueError: continue
        end = utc(h["to"]) if h.get("to") else 0
        for s in h.get("sources", []):
            if s[0].endswith(".jsonl") and not h["finished"]:
                try: end = max(end, os.path.getmtime(s[0]))
                except OSError: pass
        for t in h.get("tasks") or []:
            if h.get("from"): by[t].append(dict(agent=h["agent"], role=h["role"], begin=utc(h["from"]), end=end, over=h["finished"]))
    return by


def holder(who, alive):
    live = [a for a in alive if a["role"] in who and not a["over"] and time.time() - a["end"] < 1800]
    if not live: return None
    a = max(live, key=lambda a: a["end"])
    return dict(user=None, role=a["role"], role_label=ROLES.get(a["role"], a["role"]), agent=a["agent"], alive=True)


def tasks_of(id, steps, lines, alive, small_rule, open_time):
    keys = [k["key"] for k in steps]
    T = {k["key"]: dict(state="todo", since=None, returned=0, by=None, events=[]) for k in steps}
    last, unknown = 0, []
    subs = [c for c in lines if c[3] == "design" and c[2] == "submit"]
    if small_rule and "study" in T and subs and (subs[0][5].startswith("small:") or subs[0][0] < "2026-12-29 23:36"): T["study"]["state"] = "out"
    def reset(n):
        for k in keys[n + 1:]:
            if T[k]["state"] != "out": T[k].update(state="todo", since=None)
    for c in lines:
        if c[3] not in T: unknown.append(c[3]); continue
        n, t, at = keys.index(c[3]), T[c[3]], local(c[0]); last = at
        t["events"].append(dict(at=at, verb=c[2], role_label=ROLES.get(re.sub(r"-[a-z]$", "", c[4]), c[4]), text=c[5]))
        if c[2] == "submit": t.update(state="review", since=at, by=ROLES.get(re.sub(r"-[a-z]$", "", c[4]), None)); reset(n)
        elif c[2] == "pass": t.update(state="done", since=at)
        else:
            to = c[6] if c[6] in keys[:n] else c[3]
            t["returned"] += 1; T[to].update(state="doing", since=at)
            if to != c[3]: reset(keys.index(to))
    left = [k for k in steps if T[k["key"]]["state"] not in ("done", "out")]
    begun = [(a["role"], a["begin"]) for a in alive if a["begin"] >= last - 60 or a["end"] > last + 300] + open_time
    for role, at in begun:
        k = next((k for k in left if role in k.get("author", [])), None)
        if k and T[k["key"]]["state"] == "todo": T[k["key"]].update(state="doing", since=max(at, last))
    for k in steps:
        t = T[k["key"]]
        t["holder"] = holder(k.get("reviewer" if t["state"] == "review" else "author", []), alive) if t["state"] in ("doing", "review") else None
    return T, unknown


def blocked_because(s):
    """The newest line of the PM which says that it waits. A line of his about something else is no reason."""
    said = [(m[1] + (m[2] or " 00:00"), m[3]) for m in re.finditer(r"^- (\d{4}-\d\d-\d\d)( \d\d:\d\d)? (?:pm|PM): (.*)$", s, re.M) if re.search(r"\b(blocked|waits?|paused|needs|to create tasks)\b", m[3], re.I)]
    if not said: return None, None
    at, text = max(said, key=lambda x: x[0])
    return re.sub(r"^(wake\.py: |blocked: |entered from docs/todo\.md; blocked: )", "", text).strip(), int(local(at))


def told_tasks(b):
    """The lines of the PM under "## Tasks" of it/B309.md (11.1); the last one of a kind counts."""
    try: s = open(f"{A.ledger}/it/{b}.md", encoding="utf8").read()
    except OSError: return {}
    sec = re.search(r"^## Tasks[ \t]*\n(.*?)(?=^## |\Z)", s, re.S | re.M)
    out = {}
    for m in re.finditer(r"^- (\d{4}-\d\d-\d\d \d\d:\d\d) (\w+) (begun|done|back)(?: (\S+))?(?: (\S+))?", sec[1] if sec else "", re.M):
        out[m[2]] = dict(at=local(m[1]), state="done" if m[3] == "done" else "doing", role=m[4], commit=m[5])
    return out


GIT = ["git", "-C", os.path.dirname(os.path.dirname(A.ledger))]


def pushed(b, at="origin/main"): return subprocess.run([*GIT, "merge-base", "--is-ancestor", f"batch{b[1:]}", at], capture_output=True).returncode == 0


def last_pushed(open_):
    """The newest delivery which is pushed, and when: the first push after which origin/main has it."""
    for n in sorted((int(m[1]) for m in (re.search(r"/B(\d+)\.md$", f) for f in glob.glob(A.ledger + "/it/B*.md")) if m), reverse=True):
        b, when = f"B{n}", None
        if b in open_ or not pushed(b): continue
        for l in subprocess.run([*GIT, "reflog", "show", "origin/main", "--format=%H %gd", "--date=unix"], capture_output=True, text=True).stdout.splitlines():
            m = re.fullmatch(r"(\w+) .*@\{(\d+)\}", l)
            if not m or not pushed(b, m[1]): break
            when = int(m[2])
        return b, when
    return None, None


def full_tests():
    """The full test of a delivery stands in no gate line while it runs; the reports of the pool know it: worktree koopa-rs-b308."""
    by = {}
    for f in glob.glob(os.path.expanduser("~/.cobaltite/pm/spool/**/*.json"), recursive=True):
        try:
            if time.time() - os.path.getmtime(f) > 2 * 86400: continue
            r = json.load(open(f, encoding="utf8"))
        except (ValueError, OSError): continue
        if not isinstance(r, dict): continue
        m = re.search(r"/koopa-rs-b(\d+)$", r.get("worktree") or "")
        if m and r.get("began") and re.search(r"pool-merge|COBALTITE_GOLDEN=full", r.get("command") or ""): by[m[1]] = min(r["began"], by.get(m[1], r["began"]))
    return by


def worked(s):
    """Minutes of the lines under "## Time" which name the kind of work; the rest belongs to the issue alone."""
    by, whole, open_time = collections.Counter(), 0, []
    sec = re.search(r"^## Time\n(.*?)(?=^## |\Z)", s, re.S | re.M)
    for l in (sec[1].split("\n") if sec else []):
        m = re.match(r"- (\d{4}-\d\d-\d\d \d\d:\d\d) → (\(open\)|(?:\d{4}-\d\d-\d\d )?\d\d:\d\d) ?(.*)", l)
        if not m: continue
        a = local(m[1])
        if m[2] == "(open)":
            r = re.search("|".join(sorted(ROLES, key=len, reverse=True)), m[3])
            if r: open_time.append((r[0], a))
            continue
        n = (local(m[2] if len(m[2]) > 5 else m[1][:11] + m[2]) - a) / 60
        if n < 0: continue
        whole += n
        k = re.search(r"\b(study|design|code|unit)\b", m[3])
        if k: by[k[1]] += n
    return by, round(whole) or None, open_time


def build():
    lines = collections.defaultdict(list)
    for l in open(A.ledger + "/gates.tsv", encoding="utf8"):
        c = l.rstrip("\n").split("\t") + [""] * 3
        if l.startswith("20") and c[2] in ("submit", "pass", "return"): lines[c[1]].append(c)
    ag, pts, notices = agents(), points(), []
    issues, extra, closed = {}, {}, {}
    for path in glob.glob(A.ledger + "/tasks/T*.md") + glob.glob(A.ledger + "/tasks/done/T*.md"):
        s = open(path, encoding="utf8", errors="replace").read(); id, was = front(s, "id"), front(s, "state")
        kind = front(s, "kind") or "code"; typ = {"code": "software"}.get(kind, kind)
        if typ not in TYPES: typ = "software"
        over = was in ("merged", "done", "dropped"); title = front(s, "title")
        if over and id not in lines:
            closed[id] = dict(id=id, title=front(s, "short") or title, state="dropped" if was == "dropped" else "done"); 
        steps = TYPES[typ]["step"]
        by, whole, open_time = worked(s)
        T, unknown = tasks_of(id, steps, lines[id], [] if over else ag[id], True, [] if over else open_time)
        for k in sorted(set(unknown)): notices.append(dict(item=id, code="unknown_kind", text=f"台账里有一行“{k}”，这个事项没有这种作业。"))
        if over: T = {k: t for k, t in T.items() if t["events"]}
        # The word of the PM, as the service takes it: what waits for the push is done, also without a line for each task.
        told = was in ("merge-queue", "ready-to-merge") and not all(t["state"] in ("done", "out") for t in T.values())
        if told: [t.update(state="done", holder=None) for t in T.values() if t["state"] != "out"]
        live = [t["state"] for t in T.values() if t["state"] != "out"]
        state = ("dropped" if was == "dropped" else "done") if over else ("ready" if TYPES[typ]["finish"] == "push" else "done") if live and all(x == "done" for x in live) else "doing" if any(x != "todo" for x in live) else "todo"
        if told: notices.append(dict(item=id, code="file_ahead", text="台账写着待推送，但是还有作业没有通过的记录。"))
        depends = re.findall(r"T\d{4}", front(s, "depends"))
        batch = front(s, "batch")
        issues[id] = dict(id=id, title=front(s, "short") or title, type=typ, state=state, priority=front(s, "priority") or "medium", points=pts.get(id), estimate_h=number(front(s, "estimate_h")),
                          flag=None, delivery=f"B{batch}" if batch.isdigit() and not over else None,
                          tasks=[dict(id=f"{id}-{n + 1}", kind=dict(id=k["key"], label=k["label"]), state=T[k["key"]]["state"], since=T[k["key"]]["since"], returned=T[k["key"]]["returned"], flag=None,
                                      holder=T[k["key"]]["holder"], author_label=T[k["key"]]["by"], estimate_h=None) for n, k in enumerate(steps) if k["key"] in T and T[k["key"]]["state"] != "out"])
        extra[id] = dict(title_en=title, branch=front(s, "branch") or None, worked=by, whole=whole, T=T, depends=depends, parent=(re.findall(r"T\d{4}", front(s, "parent")) or [None])[0],
                         sections=[dict(name=m[1].strip(), text=m[2].strip()) for m in re.finditer(r"^## ([^\n]*)\n(.*?)(?=^## |\Z)", s, re.S | re.M) if m[2].strip()], was=was, blocked=was == "blocked", because=blocked_because(s), wait_reason=front(s, "wait_reason") or None, over=over)
    open_ = {i for i, x in extra.items() if not x["over"]}
    for i in open_:
        if extra[i]["blocked"]: issues[i]["flag"] = dict(since=extra[i]["because"][1], reason=extra[i]["wait_reason"] or extra[i]["because"][0], **{"for": [dict(item=d, comment=None, user=None, words=None) for d in extra[i]["depends"] if d in open_ and issues[d]["state"] not in ("ready", "done")]})
    # A delivery is an issue too. Its tasks are those which the files have lines of.
    tests = full_tests()
    under_way = {issues[i]["delivery"] for i in open_ if issues[i]["delivery"]}
    last, at = last_pushed(under_way)
    for b in sorted(under_way | ({last} if last else set())):
        T, _ = tasks_of(b, TYPES["delivery"]["step"], lines[b], ag[b], False, [])
        for k, x in told_tasks(b).items():
            if k in T and x["at"] >= (T[k]["events"][-1]["at"] if T[k]["events"] else 0): T[k].update(state=x["state"], since=x["at"], by=ROLES.get(x["role"]) if x["state"] == "done" else None, holder=T[k]["holder"] if x["state"] != "done" else None)
        if pushed(b): T["push"].update(state="done")
        if T["it"]["state"] == "todo" and b[1:] in tests: T["it"].update(state="doing", since=tests[b[1:]])
        if b == last:  # what is pushed is done, all of it
            for t in T.values(): t.update(state="done", holder=None)
            T["push"]["since"] = at
        states = [t["state"] for t in T.values()]
        issues[b] = dict(id=b, title=f"交付 {b[1:]}", type="delivery", state="done" if b == last else "doing" if any(x != "todo" for x in states) else "todo", priority="high", points=None, estimate_h=None, flag=None, delivery=None,
                         tasks=[dict(id=f"{b}-{n + 1}", kind=dict(id=k["key"], label=k["label"]), state=T[k["key"]]["state"], since=T[k["key"]]["since"], returned=T[k["key"]]["returned"], flag=None, holder=T[k["key"]]["holder"],
                                     author_label=T[k["key"]]["by"], estimate_h=None) for n, k in enumerate(TYPES["delivery"]["step"])])
        extra[b] = dict(title_en="", branch=f"batch{b[1:]}", worked={}, whole=None, T=T, depends=[], parent=None, sections=[], blocked=False, over=False); open_.add(b)
    return dict(issues=issues, extra=extra, open=open_, notices=notices, at=time.time())


CACHE = {}


def stamp():
    f = [A.ledger + "/gates.tsv", A.ledger + "/scores.tsv", A.ledger + "/tasks", A.ledger + "/it", A.workflow] + glob.glob(A.ledger + "/it/B*.md") + glob.glob(A.ledger + "/tasks/T*.md")
    return max(os.path.getmtime(x) for x in f if os.path.exists(x))


def look():
    """Builds the answers anew when a file changed, and every 30 seconds in any case: who is at work changes without a file of the ledger."""
    s = stamp()
    if CACHE and s == CACHE["now"][1] and time.time() - CACHE["now"][0]["at"] < 30: return
    CACHE["now"] = (build(), s)


def keep_looking():
    while True:
        time.sleep(3)
        try: look()
        except Exception as e: print(f"{time.strftime('%H:%M:%S')} {type(e).__name__}: {e}", flush=True)  # a file which is just being written: again in 3 seconds


def data():
    """The last answers, at once: a page never waits for the files to be read."""
    d, s = CACHE["now"]
    return d, int(s)


def flow():
    w = tomllib.load(open(A.workflow, "rb")); text = open(A.workflow, encoding="utf8").read()
    return w, text


ORDER = dict(high=0, medium=1, low=2)
rank = lambda i: (i["type"] != "delivery", ORDER.get(i["priority"], 3), -(i["points"] or 0), i["id"])
CATEGORY = dict(todo="todo", doing="doing", review="review", done="done", dropped="out")
NEEDS = ("reason", "summary", "checks", "own", "other_user", "free", "before_done", "parts_done")


def named(label):
    return next((dict(id=k, label=v) for k, v in ROLES.items() if v == label), None)


def flag(f, of_issue): return dict(f, of_issue=of_issue) if f else None


def row(t, i):
    return dict(id=t["id"], kind=t["kind"], state=t["state"], category=CATEGORY[t["state"]], since=t["since"], returned=t["returned"], flag=flag(i["flag"], True) if t["state"] != "done" else None,
                holder=dict(t["holder"], seen=None) if t["holder"] else None, why_no_holder=None, handed_over_by=named(t["author_label"]) if t["author_label"] else None, source="none", estimate_h=None)


def common(i, d):
    ready = i["state"] == "ready"; st = "done" if ready else i["state"]
    was = d["extra"][i["id"]].get("was", "")
    return dict(id=i["id"], type=i["type"], epic=EPIC.get(i["id"]), title=i["title"], state=st, category=CATEGORY[st], file_state=was, not_pushed=ready, priority=i["priority"], points=i["points"], estimate_h=i["estimate_h"], flag=flag(i["flag"], True),
                delivery=i["delivery"], notices=[n for n in d["notices"] if n["item"] == i["id"]])


def people():
    """The members as the user confirmed them. What each does is not in the ledger, which names roles only."""
    for f in (PM + "/people.toml", A.ledger + "/studies/T1297-people.toml"):
        if os.path.exists(f):
            with open(f, "rb") as l: found = tomllib.load(l)["person"]
            return [dict(id="human", name="用户", role=None, kind="human", free=False, active=1), *(dict(id=p["id"], name=p["name"], role=p["role"], kind="agent", free=True, active=int(p.get("active", True)), good_at=p.get("good_at", [])) for p in found)]
    return []


def member(p):
    """An entry of the list as /api/people has it. The ledger names no member, so what he does is not known."""
    label = lambda id: next((e["label"] for e in EPICS["epic"] if e["id"] == id), id)
    return dict(id=p["id"], name=p["name"], role=dict(id=p["role"], label=ROLES.get(p["role"], p["role"])), good_at=[dict(id=g, label=label(g)) for g in p["good_at"]], active=bool(p["active"]), version=None, state=None, task=None, kind=None, since=None, sign=None, in_file=True)


def of_people(path, head, d):
    team = [member(p) for p in people() if p["role"]]
    if path == "/api/people":
        order = [*dict.fromkeys(p["role"]["id"] for p in team), *(r for r in ROLES if r not in ("former", "human"))]
        at = {}
        for i in d["open"]:
            for t in d["issues"][i]["tasks"]:
                if t.get("holder"): at.setdefault(t["holder"]["role"], []).append(t["id"])
        return dict(head=head, people=team, roles=[dict(id=r, label=ROLES[r], at_work=at.get(r, [])) for r in dict.fromkeys(order) if r in ROLES], epics=[dict(id=e["id"], label=e["label"]) for e in EPICS["epic"]])
    one = next((p for p in team if p["id"] == path.rsplit("/", 1)[-1]), None)
    if not one: return None
    changes = []
    for f in (PM + "/people.toml", A.ledger + "/studies/T1297-people.toml"):
        if not os.path.exists(f): continue
        l = subprocess.run(["git", "-C", os.path.dirname(f), "log", "--format=%h%x1f%ct%x1f%s", "-S", f'id = "{one["id"]}"', "--", os.path.basename(f)], capture_output=True, text=True, timeout=20).stdout
        changes = [dict(at=int(c[1]), by=None, text="加入名单", why=None, commit=c[0]) for c in (x.split("\x1f") for x in l.splitlines())][-1:]
        break
    return dict(head=head, member=one, tasks=None, record=None, changes=changes, runs=None)


def answer(path):
    if path == "/api/users": return dict(users=people())
    d, stamp_ = data(); I, X = d["issues"], d["extra"]
    head = dict(change=stamp_, mode="mirror", read_at=int(d["at"]), workflow=0, workflow_fault=None, not_pushed=sum(I[i]["state"] == "ready" for i in d["open"]), notices=d["notices"])
    if path.startswith("/api/people"): return of_people(path, head, d)
    w, text = flow(); cols = []
    for s in w["state"]:
        if not s.get("column"): continue
        c = next((c for c in cols if c["label"] == s["column"]), None)
        if c: c["states"].append(s["id"])
        else: cols.append(dict(column=len(cols) + 1, label=s["column"], states=[s["id"]]))
    where = {s: c["column"] for c in cols for s in c["states"]}
    if path == "/api/workflow":
        kinds = {k["key"]: k["label"] for t in TYPES.values() for k in t["step"]}
        pairs = lambda m: [dict(id=k, label=v) for k, v in m.items()]
        return dict(head=head, states=[dict(id=s["id"], label=s["label"], category=CATEGORY.get(s["id"], s["category"]), column=where.get(s["id"])) for s in w["state"]], columns=cols, types=pairs({k: t["label"] for k, t in TYPES.items()}),
                    kinds=pairs(kinds), roles=pairs({**ROLES, "human": "用户"}), flags=[dict(id=f["id"], label=f["label"]) for f in w.get("flag", [])], text=text,
                    workflows=[dict(name=x["name"], label=x["label"], kinds=x.get("kinds", []), start=x["start"], states=x["states"], transitions=[dict(id=y["id"], label=y["label"], to=y["to"], needs=y.get("needs", []), counts=y.get("counts", False), **{"from": y["from"]},
                                    roles=[q for r in y["roles"] for q in w.get("groups", {}).get(r, [r])]) for y in x["transition"]]) for x in w["workflow"]])
    if path == "/api/board":
        begun = [I[i] for i in d["open"] if I[i]["state"] != "todo"]
        cards = [dict(common(i, d), issue=i["id"], kind=None, column=where.get("done" if i["state"] == "ready" else i["state"], 1), since=None, returned=sum(t["returned"] for t in i["tasks"]), holder=None, why_no_holder=None, source="none",
                      tasks=[row(t, i) for t in i["tasks"]]) for i in sorted(begun, key=lambda i: (i["state"] in ("ready", "done"), *rank(i)))]
        return dict(head=head, columns=[dict(c, count=sum(x["column"] == c["column"] for x in cards), more=0, waiting_behind=0) for c in cols], cards=cards,
                    scope=dict(sprint=None, why="没有进行中的 Sprint", goal=None, **{"from": None, "to": None}, waiting=len(d["open"]) - len(begun)))
    if path == "/api/backlog":
        now = time.localtime(); day = lambda n: int(time.mktime((now.tm_year, now.tm_mon, now.tm_mday + n, 9, 0, 0, 0, 0, -1))); t0 = 0 if now.tm_hour >= 9 else -1
        sprints = [dict(id=time.strftime("%Y-%m-%d", time.localtime(day(t0 + n))), state=["running", "next", "planned"][n], exists=False, **{"from": day(t0 + n), "to": day(t0 + n + 1)}, goal=None, issues=[], hours=0, done=0) for n in range(3)]
        l = sorted((I[i] for i in d["open"]), key=lambda i: (i["state"] == "todo", *rank(i)))
        full = lambda i: dict(common(i, d), came_from=None, tasks=[row(t, i) for t in i["tasks"]])
        left, over = [i for i in l if i["state"] not in ("ready", "done")], [i for i in l if i["state"] == "ready"]
        return dict(head=head, sprints=[s for s in sprints if s["id"] >= FIRST_SPRINT][:2], backlog=dict(count=len(left), after=None, issues=[full(i) for i in left], not_pushed=[full(i) for i in over]))
    m = re.fullmatch(r"/api/issues/([TB]\d+)", path)
    if m and m[1] in I:
        i, x = I[m[1]], X[m[1]]; links = []
        def add(j, kind, direction, label):
            if j in I: c = common(I[j], d); links.append(dict(kind=kind, direction=direction, label=label, planned=False, issue=j, title=c["title"], state=c["state"], category=c["category"]))
        if i["type"] == "delivery": [add(j, "contains", "out", "包含") for j in sorted(d["open"]) if I[j]["delivery"] == i["id"]]
        if i["delivery"]: add(i["delivery"], "contains", "in", "包含于")
        if x["parent"]: add(x["parent"], "part_of", "out", "属于")
        [add(j, "part_of", "in", "下级") for j in sorted(X) if X[j]["parent"] == i["id"]]
        [add(j, "waits_for", "out", "等待") for j in x["depends"]]; [add(j, "waits_for", "in", "被等待") for j in sorted(d["open"]) if i["id"] in X[j]["depends"]]
        def wf(kind): return next((y for y in w["workflow"] if kind in y.get("kinds", [])), next(y for y in w["workflow"] if not y.get("kinds")))
        def events(k):
            n = 1
            for e in x["T"][k]["events"]:
                yield dict(at=int(e["at"]), verb=e["verb"], by=None, role=named(e["role_label"]) or dict(id="", label=e["role_label"]), round=n, text=e["text"], cause=None, fault=None); n += e["verb"] == "return"
        tasks = [dict(row(t, i), worked_h=x["worked"][t["kind"]["id"]] / 60 if x["worked"].get(t["kind"]["id"]) else None, left_out=None, events=list(events(t["kind"]["id"])),
                      transitions=[dict(id=y["id"], label=y["label"], to=y["to"], roles=[q for r in y["roles"] for q in w.get("groups", {}).get(r, [r])], needs=y.get("needs", []), counts=False, confirm=[], hint=None, refused="mirror") for y in wf(t["kind"]["id"])["transition"] if t["state"] in y["from"]]) for t in i["tasks"]]
        return dict(common(i, d), head=head, labels=[], due=None, pushed=None, long_title=x["title_en"] if x["title_en"] != i["title"] else None, worked_h=x["whole"] / 60 if x["whole"] else None, sprint=None, branch=x["branch"], worktree=None, links=links, references=[], claims=[],
                    sections=[dict(s, version=1) for s in x["sections"]], tasks=tasks, comments=[], log=[], without_record=x["over"] and not tasks)
    return None


def known():
    d = data()[0]
    return {i: dict(title=x["title"], state="done" if x["state"] == "ready" else x["state"], category=CATEGORY["done" if x["state"] == "ready" else x["state"]], tasks=x["tasks"], extra=d["extra"].get(i, {})) for i, x in d["issues"].items()}


KNOWLEDGE = Knowledge(A.ledger, PM, known, lambda i: (EPIC.get(i) or {}).get("label"))
FILES = Files(KNOWLEDGE)
MIME = dict(html="text/html; charset=utf-8", js="text/javascript", css="text/css", svg="image/svg+xml", woff2="font/woff2")


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def send(self, status, body, mime):
        self.send_response(status); self.send_header("Content-Type", mime); self.send_header("Content-Length", str(len(body))); self.send_header("Cache-Control", "no-cache"); self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers(); self.wfile.write(body)

    def json(self, status, what): self.send(status, json.dumps(what, ensure_ascii=False).encode(), "application/json; charset=utf-8")

    def do_GET(self):
        path = self.path.split("?")[0]
        if self.headers.get("Host", "").rsplit(":", 1)[0] not in ("127.0.0.1", "localhost"): return self.json(403, dict(error="not_allowed", message="Only for this machine."))
        if path.startswith("/api/"):
            try:
                asked = FILES.answer(unquote(path), parse_qs(self.path.partition("?")[2]))
                if asked: return self.json(*asked)
                a = KNOWLEDGE.answer(unquote(path), parse_qs(self.path.partition("?")[2])) or ledger_more.answer(self.path, data, answer, ROLES, A.ledger, TYPES) or answer(path)
            except Exception as e: return self.json(500, dict(error="internal", message=f"{type(e).__name__}: {e}"))
            return self.json(200, a) if a else self.json(404, dict(error="not_found", message=f"没有 {path.rsplit('/', 1)[-1]}。"))
        dist = os.path.join(os.path.dirname(HERE), "dist"); f = os.path.realpath(dist + path)
        if not f.startswith(os.path.realpath(dist) + "/") or not os.path.isfile(f): f = dist + "/index.html"
        try: self.send(200, open(f, "rb").read(), MIME.get(f.rsplit(".", 1)[-1], "application/octet-stream"))
        except OSError: self.json(503, dict(error="not_found", message="dist/ is missing: npm run build"))

    def do_POST(self): self.json(423, dict(error="mirror", message="The files of the ledger rule; nothing is changed here."))
    do_PUT = do_PATCH = do_DELETE = do_POST

    def log_message(self, *a): pass


class Server(ThreadingHTTPServer):
    # A new version starts beside the old one, which is stopped when the new one answers: the user's page is never away.
    allow_reuse_port = True
    daemon_threads = True


if __name__ == "__main__":
    look()
    KNOWLEDGE.answer("/api/spaces", {})  # these read many files the first time
    for path in ("/api/cost", "/api/burn"): ledger_more.answer(path, data, answer, ROLES, A.ledger, TYPES)
    threading.Thread(target=keep_looking, daemon=True).start()
    print(f"http://127.0.0.1:{A.port}/", flush=True)
    Server(("127.0.0.1", A.port), Handler).serve_forever()
