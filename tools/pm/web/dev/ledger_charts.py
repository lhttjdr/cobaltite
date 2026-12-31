"""Answers for the charts of 报表 beside those of ledger_more.py. Read only: the task files of the ledger as each hour of its git history
has them, and as they stand now. What was not written then is not made up: a count of those without an estimate goes with the hours."""
import subprocess, threading, time

SINCE = "2026-12-22"
CATEGORY = dict(merged="done", done="done", dropped="dropped", running="doing", doing="doing", fix="doing", returned="doing", review="review")
CATEGORY.update({"ready-to-merge": "ready", "merge-queue": "ready"})  # all others are todo: planned, todo, open, waiting, blocked
STATES = ("todo", "doing", "review", "ready", "done", "dropped")
LOCK, KEPT = threading.Lock(), {}


def git(ledger, *words): return subprocess.run(["git", "-C", ledger, *words], capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=60).stdout


def number(s):
    try: return float(s.split()[0])
    except (ValueError, IndexError): return None


def tasks(ledger, commit):
    """{id: (category, estimate or None, share which is left, is high)} of a commit; None: the files as they are now."""
    heads = {}
    words = ["-E", "-e", "^(id|state|estimate_h|progress|priority):"]
    for line in git(ledger, "grep", *(words + [commit] if commit else ["--untracked", *words]), "--", "tasks").splitlines():
        if commit: line = line.split(":", 1)[1]
        file, key, value = (line.split(":", 2) + ["", ""])[:3]
        heads.setdefault(file, {}).setdefault(key, value.split("#")[0].strip())
    found = {}
    for h in heads.values():
        if not h.get("id", "").startswith("T"): continue
        state = CATEGORY.get((h.get("state", "").split() or [""])[0], "todo")
        left = 0.0 if state in ("done", "dropped") else 1 - min(max(number(h.get("progress", "")) or 0, 0), 100) / 100
        found[h["id"]] = (state, number(h.get("estimate_h", "")), left, h.get("priority") == "high")
    return found


def history(ledger):
    """(time, tasks) of the last commit of each hour, and of now. A commit never changes, so each is read once."""
    hours = {}
    for line in git(ledger, "log", "main", f"--since={SINCE}", "--format=%H %ct", "--", "tasks").splitlines():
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


def burn(ledger):
    if ANSWER.get("until", 0) > time.time(): return dict(ANSWER["burn"])
    points = history(ledger); series = {}
    for name, take in (("all", lambda t: True), ("high", lambda t: t[3])):
        counts, hours = steps(points, take, one), steps(points, take, hours_of)
        row = lambda s: dict(zip(("left", "added", "done", "dropped"), (round(v, 2) for v in s)))
        series[name] = [dict(count=row(c), hours=row(h), states={s: sum(t[0] == s and take(t) for t in now.values()) for s in STATES}) for (_, now), c, h in zip(points, counts, hours)]
    open_ = [t for t in points[-1][1].values() if t[0] not in ("done", "dropped")]
    at = time.localtime(); nine = lambda n: int(time.mktime((at.tm_year, at.tm_mon, at.tm_mday + n, 9, 0, 0, 0, 0, -1))); start = nine(0 if at.tm_hour >= 9 or time.strftime("%Y-%m-%d") == "2027-01-01" else -1)
    answer = dict(points=[dict(at=p[0], all=a, high=h) for p, a, h in zip(points, series["all"], series["high"])],
                without_estimate=dict(all=sum(t[1] is None for t in open_), high=sum(t[1] is None and t[3] for t in open_)),
                # Which issues a sprint has does not stand in the files.
                sprint=dict(id=time.strftime("%Y-%m-%d", time.localtime(start)), begin=start, end=start + 86400, issues=None, points=[]))
    ANSWER.update(burn=answer, until=time.time() + 60)
    return dict(answer)
