#!/usr/bin/env python3
"""compare.py <pm-server> <database> [<repository>] [-- more words for pm-server]: the ledger of files against the database.

Follows the ledger once, then puts side by side what its scripts say and what the service says: tasks by state and
priority, the gates of each open task (gate.py), points and order (score.py), the counts of work (gate.py list), and the lines of wake.py. Each difference
is printed with its cause when the design names one, and as UNEXPLAINED when not. Reads only; ends with 1 when something
is unexplained. When the ledger changes meanwhile, it begins again."""
import collections
import contextlib
import glob
import io
import json
import os
import re
import sqlite3
import subprocess
import sys

STATES = {"merged": "done", "planned": "todo", "open": "todo", "running": "doing", "review": "doing", "ready-to-merge": "merge-queue", "waiting": "blocked", **dict.fromkeys(("study", "design", "code", "unit"), "doing")}
PRIORITIES = {"1": "high", "2": "medium", "3": "low"}
GATE_WORDS = {"todo": "open", "review": "submitted", "done": "passed", "skipped": "passed", "returned": "returned", "doing": "open", "blocked": "open"}
found = []


def differ(what, of, script, service, cause=None):
    found.append((what, of, script, service, cause))


def script(ledger, name, *words, change=lambda source: source, given=()):
    """Runs a script of the ledger here, without what it starts besides. `change`: its source is run with this change."""
    path = os.path.join(ledger, name)
    source = change(open(path, encoding="utf8").read().replace("../../tools/pm/recorders/usage.py", "none"))
    out, argv, at = io.StringIO(), sys.argv, os.getcwd()
    try:
        sys.argv = [path, *words]
        with contextlib.redirect_stdout(out), contextlib.suppress(SystemExit):
            exec(compile(source, path, "exec"), {"__file__": path, "__name__": "__main__", **dict(given)})
    finally:
        sys.argv = argv
        os.chdir(at)
    return out.getvalue()


def heads(ledger):
    tasks = {}
    for path in glob.glob(f"{ledger}/tasks/T*-*.md") + glob.glob(f"{ledger}/tasks/done/T*-*.md"):
        head = open(path, encoding="utf8", errors="replace").read().split("\n---\n")[0]
        get = lambda name, head=head: (re.findall(rf"^{name}:[ \t]*(.*)$", head, re.M) or [""])[-1].strip()
        tasks[re.match(r"T\d+", os.path.basename(path))[0]] = {"get": get, "done": "/done/" in path}
    return tasks


def compare(ledger, db, figures):
    db = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    files, counts = heads(ledger), {}
    rows = {r[0]: r[1:] for r in db.execute("SELECT i.id, i.state, t.priority, t.template FROM item i JOIN task t ON t.item = i.id")}
    for of, name in ((1, "state"), (2, "priority")):
        word = lambda t: STATES.get(t["get"]("state"), t["get"]("state")) if name == "state" else (lambda p: PRIORITIES.get(p, p))((t["get"]("priority").split() or [""])[0])
        a = collections.Counter(word(t) for t in files.values())
        b = collections.Counter(r[of - 1] or "" for r in rows.values())
        counts[name] = (dict(a), dict(b))
        if a != b:
            differ(name, "all", dict(a), dict(b))
    for of in sorted(set(files) ^ set(rows)):
        differ("task", of, of in files, of in rows)

    # Gates: state and returns of each step of each open task.
    said, steps = json.loads(script(ledger, "gate.py", "json")), collections.defaultdict(dict)
    returns = collections.Counter()
    for item, key, state in db.execute("SELECT i.parent, s.key, i.state FROM item i JOIN step s ON s.item = i.id"):
        steps[item][key] = GATE_WORDS.get(state, state)
    for item, key in db.execute("SELECT i.parent, s.key FROM review r JOIN item i ON i.id = r.item JOIN step s ON s.item = i.id WHERE r.verdict = 'return' AND r.kind = 'step'"):
        returns[item, key] += 1
    same = 0
    for task, gates in said["tasks"].items():
        for key, state in gates["gates"].items():
            mine = (steps[task].get(key), returns[task, key])
            if mine == (state, gates["returns"][key]):
                same += 1
            elif rows[task][2] != "software" and mine[0] is None and state == "open":
                differ("gate", f"{task} {key}", state, "-", "gate.py shows four gates for each task; the template of this one has other steps")
            else:
                differ("gate", f"{task} {key}", (state, gates["returns"][key]), mine)
    counts["gates"] = (sum(len(g["gates"]) for g in said["tasks"].values()), same)
    for batch, gates in said["batches"].items():
        for key, state in gates.items():
            mine = steps[f"B{int(batch):03}"].get(key, "open")
            if mine != state:
                differ("gate", f"B{batch} {key}", state, mine)

    # Points and order. A cause is not assumed: score.py is run again with what the service knows in place of the figure
    # `progress` of the file, and has to come to the same points and order as the service.
    points = {p["id"]: p for p in figures["points"]}

    def scores(written=False, hours=False):
        def change(source):
            if written:
                source, inherits = re.subn(r"if T\[i\]\['p'\] >= 60: continue", "if MINE.get(i, {}).get('written'): continue", source)
                source, factor = re.subn(r"\(1\.2 if t\['state'\] in \([^)]*\) and t\['p'\] >= 60 else 1\)", "(1.2 if MINE.get(i, {}).get('written') else 1)", source)
                if (inherits, factor) != (1, 1):
                    sys.exit("score.py has another form: compare.py cannot put the state of the code into it")
            if hours:
                source, count = re.subn(r"^own = dict\(P\)$", "own = dict(P)\nREST = {i: MINE[i]['progress'] if i in MINE else t['p'] for i, t in T.items()}", source, flags=re.M)
                source, rest = re.subn(r"min\(t\['p'\], 95\)", "min(REST[i], 95)", source)
                if (count, rest) != (1, 1):
                    sys.exit("score.py has another form: compare.py cannot put the hours left into it")
            return source

        found = {}
        for line in script(ledger, "score.py", "100000", change=change, given={"MINE": points}).splitlines():
            if m := re.match(r"\s*(\d+)\s+(\d+)(\^?)\s+(\w+)\s+(T\d+)", line):
                found[m[5]] = (int(m[1]), int(m[2]))
        return found

    near = lambda a, b: abs((a or 0) - b) <= 0.5 + 1e-9
    fits = lambda task, said: task in said and near(points[task]["order"], said[task][0]) and near(points[task]["points"], said[task][1])
    scored = scores()
    causes = [
        ("proved: written code is a state here, a figure of the file there (6.1)", scores(written=True)),
        ("proved: hours left follow from the steps here, from the figure of the file there", scores(hours=True)),
        ("proved: both, written code and hours left", scores(written=True, hours=True)),
    ]
    same = 0
    for task, (order, own) in scored.items():
        mine = points.get(task)
        if mine and fits(task, scored):
            same += 1
            continue
        cause = next((words for words, said in causes if mine and fits(task, said)), None)
        what = (round(mine["points"] or 0, 1), round(mine["order"], 1), f"progress {mine['progress']}, {'written' if mine['written'] else 'not written'}") if mine else None
        differ("points", task, (own, order, f"progress {files[task]['get']('progress')}"), what, cause)
    for task, mine in points.items():
        if mine["points"] is not None and task not in scored:
            differ("points", task, None, mine["points"])
    counts["points"] = (len(scored), same)

    # The three counts at the head of `pm wake`, against the states of the files and the list of gate.py.
    load, state_of = figures["wake"]["load"], lambda t: STATES.get(files[t]["get"]("state"), files[t]["get"]("state"))
    in_state = lambda *states: sum(state_of(t) in states for t in files)
    listed = [line.split()[0] for line in script(ledger, "gate.py", "list").splitlines() if "| PM: get the " in line]
    waits = [t for t in listed if state_of(t) in ("doing", "blocked", "merge-queue")]
    waits += [b for b, gates in said["batches"].items() for state in gates.values() if state == "submitted"]
    counts["load"] = {"in_work": (in_state("doing", "blocked"), load["in_work"]), "through": (in_state("merge-queue"), load["through"]), "reviews": (len(waits), sum(load["reviews"].values()))}
    for name, (theirs, mine) in counts["load"].items():
        if theirs != mine:
            differ("load", name, theirs, mine)

    # Wake.
    lines = collections.defaultdict(set)
    for line in figures["wake"]["lines"]:
        lines[line["item"].split(".")[0]].add(line["kind"])
    kinds = {"BLOCKED": {"BLOCKED", "PAUSED", "RESUME"}, "READY-TO-CLOSE": {"CLOSE", "PAUSED"}}
    mine_said, theirs = set(), collections.Counter()
    ready = {t["id"] for t in figures["next"]["ready"]}
    refused = {t["id"]: t["action"] for t in figures["next"]["refused"]}
    same = 0
    for line in script(ledger, "wake.py").splitlines()[1:]:
        kind, task = line.split()[:2]
        theirs[kind] += 1
        if kind in kinds and lines[task] & kinds[kind] or kind == "DISPATCH" and task in ready:
            same += 1
            mine_said.add(task)
        elif kind == "DISPATCH":
            differ("wake", f"{kind} {task}", "yes", refused.get(task, "no"), "a dispatch would be refused" if task in refused else None)
        elif kind == "MOVE-TO-DONE":
            differ("wake", f"{kind} {task}", "yes", "no", "about the folder of the file, which the service does not have")
        elif kind == "STALE":
            differ("wake", f"{kind} {task}", "yes", sorted(lines[task]) or "no", "no user is assigned while the files rule: STALE needs one" if lines[task] or rows[task][0] == "doing" else None)
        else:
            differ("wake", f"{kind} {task}", "yes", sorted(lines[task]) or "no")
    counts["wake"] = (dict(theirs), dict(collections.Counter(l["kind"] for l in figures["wake"]["lines"])), same)
    return counts


def main():
    words = sys.argv[1:]
    more = words[words.index("--") + 1:] if "--" in words else []
    words = words[: words.index("--")] if "--" in words else words
    server, db = words[:2]
    repository = os.path.abspath(words[2] if len(words) > 2 else os.path.expanduser("~/Workspaces/koopa-rs"))
    run = lambda command: subprocess.run([server, command, "--db", db, "--repository", repository, *more], check=True, capture_output=True, text=True).stdout
    for _ in range(10):
        run("mirror")
        found.clear()
        counts = compare(f"{repository}/.claude/ledger", db, json.loads(run("figures")))
        if "nothing was changed" in run("mirror"):
            break
    else:
        sys.exit("the ledger changed each time")
    for name, value in counts.items():
        print(f"{name}: {value}")
    causes = collections.defaultdict(list)
    for what, of, theirs, mine, cause in found:
        causes[what, cause or "UNEXPLAINED"].append(f"{of}: {theirs} / {mine}")
    for (what, cause), lines in sorted(causes.items(), key=lambda c: (c[0][1] != "UNEXPLAINED", c[0])):
        print(f"\n{what}: {len(lines)}, {cause}")
        print(*(f"  {line}" for line in lines[: 60 if cause == "UNEXPLAINED" else 12]), sep="\n")
    sys.exit(any(cause is None for *_, cause in found))


if __name__ == "__main__":
    main()
