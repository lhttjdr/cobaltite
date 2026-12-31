"""machines_replay.py [<until>]: the requests of pool-run.sh of 2026-12-31 from 18:00 on, placed in four ways (DESIGN.md, 6.3).
A study, no part of the service. The figures of the design: machines_replay.py 1798711560. Reads ~/.cobaltite/pm/spool.

  as it was   what happened
  emptiest    the machine with the fewest runs
  designed    6.3: the emptiest by the larger of runs / places and load / (3 x cores); full at 1; the delivery first
  limits      what the first version of the design wrote: at most 1.25 x cores by guessed cores, one heavy run on a machine, a
              later request passes a waiting one only when it is small. The replay which stood beside it left out the last two.

The work of a run comes from what happened: a machine which is asked for more than its cores gives each run less in proportion.
Nobody measured how many cores a run wants, so the truth is tried at half, once and one and a half times the table `cores`.
"designed" knows only what it would measure: the load of the last full minute. "limits" guesses by the table, whatever the truth.
Not in it: that agents ask later when a run ends later; runs repeated because of a full disk or a hung machine; machines started
earlier; machines held for the delivery; that a load is higher than the cores that are wanted.
"""
import collections
import glob
import json
import os
import re
import sys
import time

CORES, PLACES, MINUTE = 32, 5, 60
SPOOL = os.path.expanduser("~/.cobaltite/pm/spool")
START = time.mktime((2026, 12, 31, 18, 0, 0, 0, 0, -1))
UNTIL = float(sys.argv[1]) if len(sys.argv) > 1 else time.time()
# Those which ran at the end: from their start, with 90 seconds for coming up, for 3 hours. The others are known only by their runs.
UP = {"i-01708e42b0b4ba351": (17, 20, 23), "i-04903a733a23e9725": (18, 33, 40), "i-051e9a4f7e9256f68": (18, 49, 43), "i-0642e5c8a49b7d09c": (18, 55, 55), "i-02c723d7a47226ff1": (19, 2, 30)}


def cores(command):
    if re.search(r"precheck|three_ways|golden=?full|--workspace|it307", command):
        return 28
    if re.search(r"oracle|\.sh", command):
        return 16
    return 12 if re.search(r"cargo (test|build|check|clippy)", command) else 3


def requests():
    order, last = {"asked": 0, "began": 1, "ended": 2}, {}
    for path in glob.glob(f"{SPOOL}/*.json"):
        r = json.load(open(path))
        if r["request"] not in last or order[r["event"]] > order[last[r["request"]]["event"]]:
            last[r["request"]] = r
    runs = [r for r in last.values() if r["began"] and r["ended"] and START - 3600 < r["ended"] < UNTIL]
    for r in runs:
        r["guess"] = cores(r["command"] or "")
        r["delivery"] = bool(re.search(r"-b30\d", r["worktree"]))
    return sorted(runs, key=lambda r: r["asked"])


def share(on):
    """What each run gets of the cores it wants."""
    return min(1, CORES / max(sum(r["wants"] for r in on), 1e-9))


def works(runs):
    """The work of each run in core-seconds, and how it would have lasted alone."""
    machines = collections.defaultdict(list)
    for r in runs:
        machines[r["machine"]].append(r)
        r["work"] = 0
    for on in machines.values():
        moments = sorted({t for r in on for t in (r["began"], r["ended"])})
        for a, b in zip(moments, moments[1:]):
            now = [r for r in on if r["began"] <= a and r["ended"] >= b]
            for r in now:
                r["work"] += (b - a) * r["wants"] * share(now)
    for r in runs:
        r["alone"] = r["work"] / r["wants"]
    life = {m: [min(r["began"] for r in on), max(r["ended"] for r in on)] for m, on in machines.items()}
    for m, (hour, minute, second) in UP.items():
        if m in life:
            start = time.mktime((2026, 12, 31, hour, minute, second, 0, 0, -1))
            life[m] = [min(life[m][0], start + 90), start + 3 * 3600]
    return life


def replay(runs, life, way):
    left, waiting, on, times = list(runs), [], {m: [] for m in life}, {}
    load, now, measured = collections.Counter(), left[0]["asked"], 0

    def full(m, r):
        """How full a machine is, or None when it does not get this run."""
        if not life[m][0] <= now or life[m][1] - now < r["alone"]:
            return None
        if way == "limits":
            used = sum(x["guess"] for x in on[m])
            heavy = r["guess"] >= CORES / 2 and any(x["guess"] >= CORES / 2 for x in on[m])
            return None if on[m] and (used + r["guess"] > 1.25 * CORES or heavy) else used
        places = len(on[m]) / PLACES
        much = max(places, load[m] / (3 * CORES)) if way == "designed" else places
        return None if much >= 1 else much

    while left or waiting or any(on.values()):
        if now >= measured + MINUTE:
            measured = now // MINUTE * MINUTE
            load.update({m: sum(r["wants"] for r in on[m]) - load[m] for m in on})
        waiting.sort(key=lambda r: (not r["delivery"], r["asked"]))
        behind = False
        for r in list(waiting):
            if any(x["worktree"] == r["worktree"] for all_ in on.values() for x in all_):
                continue  # one run at a time for each worktree
            if behind and way == "limits" and not (r["guess"] <= 4 and r["alone"] <= 180):
                continue
            fits = [(f, m) for m in on if (f := full(m, r)) is not None]
            if not fits and not any(on.values()) and not any(a > now for a, _ in life.values()):
                fits = [(0, max(life, key=lambda m: life[m][1]))]  # its machine is gone in the replay
            if fits:
                on[min(fits)[1]].append(r)
                r["rest"], times[r["request"]] = r["work"], [now, None]
                waiting.remove(r)
            else:
                behind = True
        ends = [now + r["rest"] / (r["wants"] * share(rs)) for rs in on.values() for r in rs]
        following = [left[0]["asked"]] if left else []
        following += [a for a, _ in life.values() if a > now] + ends + ([(now // MINUTE + 1) * MINUTE] if waiting or ends else [])
        step = max(min(following) - now, 1e-3)
        for m, rs in on.items():
            part = share(rs)
            for r in rs:
                r["rest"] -= step * r["wants"] * part
            for r in [r for r in rs if r["rest"] <= 1e-2 * r["wants"]]:
                times[r["request"]][1] = now + step
                rs.remove(r)
        now += step
        while left and left[0]["asked"] <= now:
            waiting.append(left.pop(0))
    return times


def tell(name, runs, times):
    middle = lambda values, part: sorted(values)[min(len(values) - 1, int(part * len(values)))]
    runs = [r for r in runs if r["asked"] >= START]
    total = lambda some: sum(times[r["request"]][1] - r["asked"] for r in some) / 60
    wait = [(times[r["request"]][0] - r["asked"]) / 60 for r in runs]
    drawn = [(times[r["request"]][1] - times[r["request"]][0]) / max(r["alone"], 1) for r in runs]
    print(f"  {name:10} {len(runs)} runs {total(runs):6.0f} min; the delivery {total([r for r in runs if r['delivery']]):4.0f}; "
          f"waiting 90 of 100 {middle(wait, .9):4.1f}, longest {max(wait):4.1f}; drawn out 90 of 100 {middle(drawn, .9):.1f}, most {max(drawn):.1f}")


for truth in (0.5, 1, 1.5):
    runs = requests()
    for r in runs:
        r["wants"] = min(CORES, r["guess"] * truth)
    life = works(runs)
    print(f"the truth is {truth} x the table")
    tell("as it was", runs, {r["request"]: (r["began"], r["ended"]) for r in runs})
    for way in ("emptiest", "designed", "limits"):
        tell(way, runs, replay(runs, life, way))
