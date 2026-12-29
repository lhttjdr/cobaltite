#!/usr/bin/env python3
"""Case-table row ids which two worktrees add for different cases. Run before ids are taken and before a join.
usage: python3 -I rows.py <base worktree> [<worktree> ...]   names without koopa-rs-; the base is the newest batch tree;
without worktrees: those changed in the last 12 hours"""
import glob, os, re, sys, time, collections
W = '/home/demo/Workspaces'; base, *names = sys.argv[1:]
def rows(d):
    r = {}
    for f in glob.glob(f'{d}/design/cases/*.tsv'):
        for l in open(f, encoding='utf8', errors='replace'):
            c = l.rstrip('\n').split('\t')
            if len(c) > 2 and re.fullmatch(r'[A-Z]{2,6}-\d+', c[0]):
                r[c[0]] = re.sub(r'\W+', ' ', ' '.join(c[1:3]))[:90]
    return r
main = rows(f'{W}/koopa-rs-{base}'); seen = collections.defaultdict(lambda: collections.defaultdict(list))
fresh = lambda d: max([os.path.getmtime(f) for f in glob.glob(f'{d}/design/cases/*.tsv')] or [0]) > time.time() - 12 * 3600
dirs = [f'{W}/koopa-rs-{n}' for n in names] or [d for d in sorted(glob.glob(f'{W}/koopa-rs-*')) if fresh(d)]
for d in dirs:
    for i, t in rows(d).items():
        if main.get(i) != t: seen[i][t].append(os.path.basename(d)[9:])
top = collections.Counter()
for i in seen: p, n = i.rsplit('-', 1); top[p] = max(top[p], int(n))
for i, t in sorted(seen.items()):
    if len(t) > 1 and i not in main: print('TWICE', i, ' | '.join(f'{x[:45]} [{",".join(w[:4])}]' for x, w in t.items()))
print('highest:', ' '.join(f'{p}-{n}' for p, n in sorted(top.items())))
