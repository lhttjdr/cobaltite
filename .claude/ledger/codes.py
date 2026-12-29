#!/usr/bin/env python3
"""Codes of unspecified points that a worktree adds to the tree given (default: main's): python3 -I codes.py [<worktree>]
A code with two different texts is taken twice: one of the tasks has to change it. Run it before a new code is taken and before each batch."""
import glob, os, re, sys
W = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..'))
def codes(d):
    r = {}
    for f in glob.glob(d + '/crates/cobaltite-rules/unspecified/*.toml'):
        s = open(f, encoding='utf8').read()
        for m in re.finditer(r'(?m)^\[(U[A-Z]{2}\d{3})\]', s):
            n = re.search(r'(?m)^name\s*=\s*"([^"]+)"', s[m.end():])
            r[m[1]] = n[1] if n else '?'
    return r
base = codes(sys.argv[1] if len(sys.argv) > 1 else W + '/koopa-rs')
new = {}
for d in sorted(glob.glob(W + '/koopa-rs-*')):
    for c, n in codes(d).items():
        if base.get(c) != n: new.setdefault(c, {}).setdefault(n, []).append(os.path.basename(d)[9:])
twice = 0
for c in sorted(new):
    two = len(new[c]) > 1 or c in base; twice += two
    print(('TWICE ' if two else '      ') + c, '; '.join(f"{n} ({', '.join(w[:3])}{', …' if len(w) > 3 else ''})" for n, w in new[c].items()))
print(f'{len(new)} new codes, {twice} taken twice')
