#!/usr/bin/env python3
"""flow.py [days=3] - the flow of the tasks, from the ledger's git history (branch main), gates.tsv and the task files.
Work in progress, throughput, cycle time (start of work to closed), age of what is in work, waits for a review,
and how many hand-ins pass the first time. What each figure means and what to do: skill pm-methods. Reads only."""
import collections, glob, os, re, statistics as S, subprocess, sys, time
os.chdir(os.path.dirname(os.path.abspath(__file__)))
days = float(sys.argv[1]) if len(sys.argv) > 1 else 3
now = time.time(); WORK = ('running', 'review'); CLOSED = ('merged', 'dropped')
out = subprocess.run(['git', 'log', '--reverse', '--first-parent', '--format=@%ct', '-p', '-U0', '--no-renames', 'main', '--', 'tasks'],
                     capture_output=True, stdin=subprocess.DEVNULL).stdout.decode('utf8', 'replace')
start, end, t, task = {}, {}, 0, ''
for l in out.split('\n'):
    if re.fullmatch(r'@\d+', l): t = int(l[1:])
    elif l.startswith('+++ '): task = (re.search(r'T\d{4}', l) or [''])[0]
    elif task and (m := re.match(r'\+state: *([\w-]+)', l)):
        if m[1] in WORK: start.setdefault(task, t); end.pop(task, None)
        elif m[1] in CLOSED: end.setdefault(task, t)
state, active = {}, {}
for f in glob.glob('tasks/T*.md') + glob.glob('tasks/done/T*.md'):
    s = open(f, encoding='utf8').read(); g = lambda k: (re.search(rf'^{k}:[ \t]*(\S*)', s, re.M) or ['', ''])[1]
    state[g('id')] = g('state'); active[g('id')] = float(re.match(r'[\d.]*', g('actual_min'))[0] or 0)
pc = lambda v, p: sorted(v)[min(len(v) - 1, int(len(v) * p))]
h = lambda x: f'{x:.1f} h' if x < 48 else f'{x/24:.1f} d'
wip = [i for i, s in state.items() if s in WORK]
fin = [i for i, e in end.items() if now - e < days * 86400 and state.get(i) == 'merged']
rate = len(fin) / days
print(f'last {days:g} days; tasks which no commit of the ledger showed in work have no cycle time')
print(f'in work {len(wip)}, throughput {rate:.1f} tasks a day' + (f"; Little: a task started now takes about {h(len(wip)/rate*24)}" if rate else ''))
cyc = [((end[i] - start[i]) / 3600, i) for i in fin if i in start and end[i] > start[i]]
if cyc:
    v = [c for c, _ in cyc]; print(f'cycle time of {len(v)} merged: median {h(S.median(v))}, 85 % within {h(pc(v, .85))}')
    e = [active[i] / 60 / c for c, i in cyc if active[i]]
    if e: print(f'flow efficiency (time worked / cycle time) of {len(e)}: median {S.median(e):.0%}')
    old = sorted(((now - start[i]) / 3600, i) for i in wip if i in start)[::-1]
    lim = pc(v, .85); late = [f'{i} {h(a)}' for a, i in old if a > lim]
    print(f'in work longer than 85 % of the others took: {len(late)}  ' + ', '.join(late[:10]))
wait, last, res = collections.defaultdict(list), {}, collections.defaultdict(lambda: [0, 0, 0]); seen = set()
for l in open('gates.tsv', encoding='utf8').read().split('\n')[1:]:
    c = l.split('\t')
    if len(c) < 5: continue
    at = time.mktime(time.strptime(c[0], '%Y-%m-%d %H:%M')); k = (c[1], 'unit' if c[3] == 'test' else c[3]); c[3] = k[1]
    if c[2] == 'submit': last[k] = at; continue
    if k in last: wait[c[3]].append((at - last.pop(k)) / 60)
    if now - at < days * 86400:
        r = res[c[3]]; r[2] += c[2] == 'return'
        if k not in seen: r[0] += 1; r[1] += c[2] == 'pass'
    seen.add(k)
for g, (n, ok, back) in res.items(): print(f'{g}: {ok} of {n} passed the first time, {back} returns, review median {S.median(wait[g] or [0]):.0f} min after the hand-in')
if last: print('waiting for a review: ' + ', '.join(f'{a} {b} {h((now-t)/3600)}' for (a, b), t in last.items()))
