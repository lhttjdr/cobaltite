#!/usr/bin/env python3
"""cost.py [YYYY-MM-DD] [<USD of the machines of that day>] - the cost of a day (user, 2027-01-01): machines and tokens, by task.

Tokens: ~/.cobaltite/pm/usage (recorders/usage.py of tools/pm keeps it current; counts only, no price).
Machines: the money of the day is laid on the runs of the pool by their minutes (~/.cobaltite/pm/spool), a share, no bill.
What cannot be told is written as unknown. It goes when the PM service has its page of costs."""
import glob, json, os, re, subprocess, sys, time
from collections import defaultdict
H = os.path.expanduser('~/.cobaltite/pm')
day = sys.argv[1] if len(sys.argv) > 1 else time.strftime('%Y-%m-%d')
local = lambda s: time.strftime('%Y-%m-%d', time.localtime(__import__('calendar').timegm(time.strptime(s[:19], '%Y-%m-%dT%H:%M:%S'))))
K = ('input', 'output', 'cache_read', 'cache_write')
tok, total, agents, unknown = defaultdict(lambda: [0] * 4), [0] * 4, 0, 0
since = time.mktime(time.strptime(day, '%Y-%m-%d'))
for f in glob.glob(H + '/usage/*.jsonl'):
    if os.path.getmtime(f) < since: continue
    lines = open(f, encoding='utf8').read().splitlines(); head = json.loads(lines[0]); mine = [0] * 4
    for l in lines[1:]:
        a = json.loads(l)
        if not a.get('at') or local(a['at']) != day: continue
        for i, k in enumerate(K):
            if isinstance(a.get(k), int): mine[i] += a[k]
            else: unknown += 1
    if not any(mine): continue
    agents += 1; tasks = head.get('tasks') or [head.get('role') or '?']
    for i in range(4): total[i] += mine[i]
    for t in tasks:
        for i in range(4): tok[t][i] += mine[i] / len(tasks)
usd = float(sys.argv[2]) if len(sys.argv) > 2 else None
if usd is None and day == time.strftime('%Y-%m-%d'):
    r = subprocess.run([os.path.expanduser('~/.cobaltite/ec2/pool.sh'), 'spend'], capture_output=True, text=True).stdout
    try: usd = json.loads(r)['usd'] if json.loads(r)['day'] == day else 0.0
    except Exception: pass
mins, runs = defaultdict(float), {}
for f in glob.glob(H + '/spool/**/*.json', recursive=True):
    try: r = json.load(open(f, encoding='utf8'))
    except Exception: continue
    if r.get('request') and r.get('began'): 
        o = runs.setdefault(r['request'], r)
        if r.get('ended'): runs[r['request']] = r
for r in runs.values():
    a, b = max(r['began'], since), min(r.get('ended') or time.time(), since + 86400)
    if b > a and (r.get('ended') or time.time() - r['began'] < 4 * 3600): mins[r.get('task') or os.path.basename(r.get('worktree') or '?').replace('koopa-rs-', '')] += (b - a) / 60
M = sum(mins.values()); n = lambda x: f'{x/1e6:.1f}M' if x >= 1e5 else f'{x/1e3:.0f}k'
print(f'{day}  machines: {"unknown" if usd is None else f"{usd:.2f} USD"}, {M/60:.1f} h of runs | agents: {agents}, tokens: output {n(total[1])}, input {n(total[0])}, cache write {n(total[3])}, cache read {n(total[2])}' + (f' | {unknown} counts unknown' if unknown else ''))
names = sorted(set(mins) | set(tok), key=lambda t: (-(mins.get(t, 0) / M if M else 0) - (tok[t][1] / total[1] if total[1] else 0)))
print('task      machine-h   USD   output  cache read')
for t in names[:int(os.environ.get('N', 15))]:
    u = '-' if usd is None or not M else f'{usd * mins.get(t, 0) / M:.2f}'
    print(f'{t:<14}{mins.get(t, 0)/60:>5.1f}{u:>8}{n(tok[t][1]):>9}{n(tok[t][2]):>11}')
