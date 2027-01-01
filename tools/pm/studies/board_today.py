#!/usr/bin/env python3
"""board_today.py [<ledger>]: what the board would show now, by the rules of DESIGN.md, 11.1 ("Issues and tasks"). A study, no part of
the service. Reads the ledger, templates/*.toml and the heads of ~/.cobaltite/pm/usage; writes nothing."""
import calendar, collections, glob, json, os, re, sys, time, tomllib
LEDGER = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/Workspaces/koopa-rs/.claude/ledger")
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
T = {t["name"]: t for t in (tomllib.load(open(f, "rb")) for f in glob.glob(HERE + "/templates/*.toml"))}
# The map agentType -> role from roles.toml, as the service reads it (DESIGN.md, 2.7).
ROLE_OF_AGENT = {r.get("agent", n): n for n, r in tomllib.load(open(HERE + "/roles.toml", "rb")).get("role", {}).items()}
when = lambda s: calendar.timegm(time.strptime(s[:19], "%Y-%m-%dT%H:%M:%S"))
local = lambda s: time.mktime(time.strptime(s[:16], "%Y-%m-%d %H:%M"))
lines = collections.defaultdict(list)
for l in open(LEDGER + "/gates.tsv", encoding="utf8"):
    c = l.rstrip("\n").split("\t") + [""] * 3
    if l.startswith("20") and c[2] in ("submit", "pass", "return"): lines[c[1]].append(c)
working = []  # agents: begun, whether at work (not finished, a sign of life in the last 2 hours), role, issues of the description
OWN = lambda role, kind: any(role in k.get("author", []) and k["key"] == kind for t in T.values() for k in t["step"])
for f in glob.glob(os.path.expanduser("~/.cobaltite/pm/usage/*.jsonl")):
    h = json.loads(open(f, encoding="utf8").readline())
    alive = not h["finished"] and time.time() - when(h["to"]) < 7200
    if when(h["to"]) < time.time() - 14 * 86400: continue
    # The order in which the issues are named stands only in the description.
    meta = glob.glob(os.path.expanduser(f"~/.claude/projects/*/*/subagents/agent-{h['agent']}.meta.json"))
    named = re.findall(r"T\d{4}", json.load(open(meta[0])).get("description", "")) if meta else []
    working.append((when(h["from"]), alive, ROLE_OF_AGENT.get(h["role"], h["role"]), list(dict.fromkeys(named))))
front = lambda s, k: (re.search(rf"^{k}:[ \t]*(.*)$", s, re.M) or [0, ""])[1].strip().strip('"')
KIND = {"code": "software"}
count, issues, notices, held = collections.Counter(), collections.Counter(), collections.Counter(), collections.Counter()
told, now = [], time.time()
for path in sorted(glob.glob(LEDGER + "/tasks/T*.md")):
    s = open(path, encoding="utf8", errors="replace").read(); id = front(s, "id"); was = front(s, "state"); kind = front(s, "kind") or "code"
    t = T[KIND.get(kind, kind)]; steps = t["step"]; keys = [k["key"] for k in steps]; state = {k: "todo" for k in keys}; back = collections.Counter()
    last = 0
    subs = [c for c in lines[id] if c[3] == "design" and c[2] == "submit"]
    if "study" in state and "design" in state and subs and (subs[0][5].startswith("small:") or subs[0][0] < "2026-12-29 23:36"): state["study"] = "out"
    for c in lines[id]:
        if c[3] not in state: notices["gate line of a kind which the issue does not have"] += 1; continue
        n = keys.index(c[3]); last = local(c[0])
        if c[2] == "submit":
            state[c[3]] = "review"
            for k in keys[n + 1:]: state[k] = "todo"
        elif c[2] == "pass": state[c[3]] = "done"
        else:
            to = c[6] if c[6] in keys[:n] else c[3]; back[c[3]] += 1; state[to] = "doing"
            if to != c[3]:
                for k in keys[keys.index(to) + 1:]: state[k] = "todo"
    # What was begun and not handed over yet stands in no gate line: an agent of the role whose description names the issue.
    left = [k for k in steps if state[k["key"]] not in ("done", "out")]; first = left[0] if left else None
    for b, alive, role, named in working:
        if was in ("merge-queue", "blocked") or not named or not (alive or was in ("doing", "running")): continue
        # Of several issues the first of which it has not handed over its own task since it began.
        at = next((t for t in named if not any(c[2] == "submit" and OWN(role, c[3]) and local(c[0]) >= b - 60 for c in lines[t])), None)
        judged = any(c[2] in ("pass", "return") and c[4] == role and local(c[0]) >= b - 60 for c in lines[id])
        k = next((k for k in left if role in k.get("author", [])), None)
        if at == id and k and not judged and state[k["key"]] == "todo":
            state[k["key"]] = "doing"
            if k is not first and state[first["key"]] == "todo": told.append(f"{id}: {k['key']} is begun, {first['key']} has no record")
    for k in left:
        if state[k["key"]] in ("doing", "review"):
            who = k.get("reviewer" if state[k["key"]] == "review" else "author", [])
            held[(state[k["key"]], "has a holder" if any(alive and r in who and id in named for _, alive, r, named in working) else "nobody now")] += 1
    count.update(state.values())
    open_ = [v for v in state.values() if v != "out"]
    issue = "ready" if all(v == "done" for v in open_) and t["finish"] == "push" else "done" if all(v == "done" for v in open_) else "doing" if any(v != "todo" for v in open_) else "todo"
    issues[(was, issue)] += 1
    if was in ("running", "doing") and issue == "todo": told.append(f"{id}: the file says {was}, no task has begun on record")
    if was == "merge-queue" and issue != "ready": told.append(f"{id}: the file says merge-queue, but {', '.join(k + ' ' + v for k, v in state.items() if v not in ('done', 'out'))}")
    if was not in ("merge-queue",) and issue in ("ready", "done"): told.append(f"{id}: everything is passed, the file says {was}")
    if was in ("todo", "planned") and issue == "doing": told.append(f"{id}: the file says {was}, but {', '.join(k + ' ' + v for k, v in state.items() if v not in ('todo', 'out'))}")
print("tasks by state", dict(count)); print("in work", dict(held)); print("issues, file -> worked out"); [print("  ", a, "->", b, n) for (a, b), n in sorted(issues.items())]
print(dict(notices)); print(len(told), "told"); [print("  ", x) for x in told]
