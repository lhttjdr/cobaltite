"""machines_replay.py [<until>]: the requests of pool-run.sh of 2026-12-31 from 18:00 on, placed in five ways (DESIGN.md, 6.3).
A study, no part of the service. The figures of the design: machines_replay.py 1798711560. Reads ~/.cobaltite/pm/spool.

  as it was   what happened
  emptiest    the machine with the fewest runs, full at 5
  load        the emptiest by the larger of runs / places and load / (3 x cores), full at 1
  designed    as "load", and not a machine with fewer minutes left than the last run of the same command took (never seen: 20)
              and 5 more (6.3)
  limits      what the first version of the design wrote: at most 1.25 x cores by guessed cores, one heavy run on a machine, a
              later request passes a waiting one only when it is small. The replay which stood beside it left out the last two.

The work of a run comes from what happened: a machine which is asked for more than its cores gives each run less in proportion.
Nobody measured how many cores a run wants, so the truth is tried at half, once and one and a half times the table `cores`.
"load" and "designed" know only what they would measure: the load of the last full minute. In all but the first the delivery comes first. "limits" guesses by the table, whatever the truth.
Not in it: that agents ask later when a run ends later; runs repeated because of a full disk or a hung machine; machines started
earlier; machines held for the delivery; that a load is higher than the cores that are wanted.
"""
import collections
import glob
import json
import math
import os
import random
import re
import statistics
import sys
import time

CORES, PLACES, MINUTE, UNKNOWN, SPARE = 32, 5, 60, 20 * 60, 5 * 60
LIFE, ORDERS = 3 * 3600, 25
SPOOL = os.path.expanduser("~/.cobaltite/pm/spool")
START = time.mktime((2026, 12, 31, 18, 0, 0, 0, 0, -1))
UNTIL = float(sys.argv[1]) if len(sys.argv) > 1 else time.time()
# Those which ran at the end, from their start. The others are known only by their runs: up from the first one on.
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
    ended = sorted((r for r in last.values() if r["began"] and r["ended"]), key=lambda r: r["ended"])
    runs = [r for r in ended if START - 3600 < r["ended"] < UNTIL]
    for r in runs:
        before = [e["ended"] - e["began"] for e in ended if e["command"] == r["command"] and e["ended"] < r["asked"]]
        r["expected"] = before[-1] if before else UNKNOWN
        r["guess"] = cores(r["command"] or "")
        r["delivery"] = bool(re.search(r"-b30\d", r["worktree"]))
    first = {}
    for r in ended:
        first[r["machine"]] = min(first.get(r["machine"], r["began"]), r["began"])
    return sorted(runs, key=lambda r: r["asked"]), first


def share(on):
    """What each run gets of the cores it wants."""
    return min(1, CORES / max(sum(r["wants"] for r in on), 1e-9))


def works(runs, first):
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
    # From when it takes runs, until when it takes new ones, and when it ends with what runs there. Those which were ended by
    # hand took no run after their last one, but nobody ends a machine with a run on it.
    life = {m: [first[m], max(r["ended"] for r in on), first[m] + LIFE] for m, on in machines.items()}
    for m, (hour, minute, second) in UP.items():
        if m in life:
            start = time.mktime((2026, 12, 31, hour, minute, second, 0, 0, -1))
            life[m] = [min(life[m][0], start + 90), start + LIFE, start + LIFE]
    return life


def replay(runs, life, way):
    left, waiting, on, times, lost = list(runs), [], {m: [] for m in life}, {}, 0
    load, now, measured = collections.Counter(), left[0]["asked"], 0

    def full(m, r):
        """How full a machine is, or None when it does not get this run."""
        begin, last_run, end = life[m]
        if not begin <= now < last_run or way == "designed" and end - now < r["expected"] + SPARE:
            return None
        if way == "limits":
            used = sum(x["guess"] for x in on[m])
            heavy = r["guess"] >= CORES / 2 and any(x["guess"] >= CORES / 2 for x in on[m])
            return None if on[m] and (used + r["guess"] > 1.25 * CORES or heavy) else used
        places = len(on[m]) / PLACES
        much = max(places, load[m] / (3 * CORES)) if way in ("load", "designed") else places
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
            fits = [(f, n, m) for n, m in enumerate(on) if (f := full(m, r)) is not None]
            if not fits and not any(on.values()) and not any(l[0] > now for l in life.values()):
                last_one = max(life, key=lambda m: life[m][1])  # no machine is left in the replay: this one stays for it
                life[last_one] = [life[last_one][0], math.inf, math.inf]
                fits = [(0, 0, last_one)]
            if fits:
                on[min(fits)[2]].append(r)
                r["rest"], times[r["request"]] = r["work"], [now, None]
                waiting.remove(r)
            else:
                behind = True
        ends = [now + r["rest"] / (r["wants"] * share(rs)) for rs in on.values() for r in rs]
        following = [left[0]["asked"]] if left else []
        following += [t for begin, _, end in life.values() for t in (begin, end) if now < t < math.inf] + ends + ([(now // MINUTE + 1) * MINUTE] if waiting or ends else [])
        step = max(min(following) - now, 1e-3)
        for m, rs in on.items():
            part = share(rs)
            for r in rs:
                r["rest"] -= step * r["wants"] * part
            over = life[m][2] <= now + step + 1e-6  # the machine is gone, and what runs there with it
            lost += sum(r["rest"] > 1e-2 * r["wants"] for r in rs) if over else 0
            for r in [r for r in rs if over or r["rest"] <= 1e-2 * r["wants"]]:
                times[r["request"]][1] = now + step
                rs.remove(r)
        now += step
        while left and left[0]["asked"] <= now:
            waiting.append(left.pop(0))
    return times, lost


def figures(runs, times):
    """Minutes from asking to the end, of all and of the delivery; how much the most drawn out run was."""
    runs = [r for r in runs if r["asked"] >= START]
    total = lambda some: sum(times[r["request"]][1] - r["asked"] for r in some) / 60
    drawn = max((times[r["request"]][1] - times[r["request"]][0]) / max(r["alone"], 1) for r in runs)
    return total(runs), total([r for r in runs if r["delivery"]]), drawn


runs, first = requests()
print(f"{sum(r['asked'] >= START for r in runs)} runs; the middle of {ORDERS} orders among equal machines, the least and the most in brackets")
for truth in (0.5, 1, 1.5):
    for r in runs:
        r["wants"] = min(CORES, r["guess"] * truth)
    lives = works(runs, first)
    all_, delivery, drawn = figures(runs, {r["request"]: (r["began"], r["ended"]) for r in runs})
    print(f"the truth is {truth} x the table\n  as it was          {all_:5.0f}  the delivery {delivery:3.0f}  most drawn out {drawn:.1f}")
    for way in ("emptiest", "load", "designed", "limits"):
        found, lost = [], 0
        for order in range(ORDERS):
            shuffled = random.Random(order).sample(sorted(lives), len(lives))
            times, gone = replay(runs, {m: list(lives[m]) for m in shuffled}, way)
            found.append(figures(runs, times))
            lost += gone
        middle = [statistics.median(f[n] for f in found) for n in range(3)]
        print(f"  {way:10} {middle[0]:5.0f} ({min(f[0] for f in found):.0f} to {max(f[0] for f in found):.0f})  the delivery {middle[1]:3.0f}  "
              f"most drawn out {middle[2]:.1f}  lost with their machine {lost / ORDERS:.1f}")
