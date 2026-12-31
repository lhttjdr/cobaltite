#!/usr/bin/env python3
"""Points and order of the open tasks: priority.md has the rule, scores.tsv the marks."""
import glob, os, re, sys
os.chdir(os.path.dirname(os.path.abspath(__file__)))
T = {}
for f in glob.glob('tasks/T*.md'):
    s = open(f, encoding='utf8').read()
    g = lambda k: (re.search(r'^%s:[ \t]*(.*)$' % k, s, re.M) or [0, ''])[1].strip().strip('"')
    if g('state') in ('merged', 'dropped', 'done'): continue
    num = lambda k, d: float((re.search(r'[\d.]+', g(k)) or [d])[0])
    T[g('id')] = dict(state=g('state'), h=num('estimate_h', 3), p=num('progress', 0), short=g('short') or g('title'),
                      dep=re.findall(r'T\d{4}', g('depends')), prio=g('priority'))
M = {}
for l in open('scores.tsv', encoding='utf8').read().split('\n')[1:]:
    c = l.split('\t')
    if len(c) < 7: continue
    m = [float(x) for x in c[1:6]]
    assert all(0 <= x <= 10 for x in m), l
    if c[0] in T: M[c[0]] = (m, c[6])
P = {}
for i, ((c, m, r, g, u), _) in M.items():
    p = 3 * c + 2.5 * m + 2 * r + 1.5 * g + u
    q = p / 10
    if c >= 10 and r >= 6: p = max(p, 80 + q)
    if m >= 10: p = max(p, 75 + q)
    if c >= 10 or c >= 6 and u >= 6 and r >= 4 or u >= 10: p = max(p, 55 + q)
    P[i] = p
own = dict(P)
for _ in T:
    for i, p in list(P.items()):
        if T[i]['p'] >= 60: continue
        for d in T[i]['dep']:
            if d in T and P.get(d, 0) < p: P[d] = p
def factor(h): return next((f for top, f in ((.5, 1.3), (2, 1.15), (5, 1), (10, .9)) if h <= top), .8)
def order(i):
    t = T[i]; rest = t['h'] * (1 - min(t['p'], 95) / 100)
    f = factor(rest)
    if i in M and max(M[i][0][1], M[i][0][3]) >= 8: f = max(f, 1)
    return P[i] * f * (1.2 if t['state'] in ('doing', 'review', 'blocked', 'ready-to-merge', 'merge-queue') and t['p'] >= 60 else 1)
if '--missing' in sys.argv:
    print(*(f"{i}\t{t['short']}" for i, t in sorted(T.items()) if i not in M), sep='\n'); sys.exit()
band = lambda p: 'now' if p >= 75 else 'next' if p >= 55 else 'later' if p >= 35 else 'shelf'
n = next((int(a) for a in sys.argv[1:] if a.isdigit()), 40)
for i in sorted(P, key=order, reverse=True)[:n]:
    c = '/'.join('%g' % x for x in M[i][0]) if i in M else 'inherited'
    up = '^' if P[i] > own.get(i, 0) else ''
    print(f"{order(i):5.0f} {P[i]:4.0f}{up:1} {band(P[i]):5} {i} {T[i]['state'][:8]:8} {T[i]['h']:g}h {c:14} {T[i]['short'][:60]}")
b = [band(p) for p in P.values()]
print({k: b.count(k) for k in ('now', 'next', 'later', 'shelf')}, 'without marks:', len(set(T) - set(P)))
