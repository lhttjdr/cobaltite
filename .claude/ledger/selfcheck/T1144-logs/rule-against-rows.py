#!/usr/bin/env python3
"""T1144: the statements of the rows, run against the rule of the design (rule-model.py) and against the pages.
Each line: row, statement, values, and what the row expects: lines and branch, `refused`, or the lines and `stops`."""
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location('m', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'rule-model.py')); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
f = lambda n, *a: ('f', n, a)
SH = lambda v='X': f('SHOW', v); CH = lambda v='X': f('CHANGE', v); CO = lambda: f('COUNT'); AD = lambda a='X', b='Y': f('ADDUP', a, b); HALF = lambda: f('HALF', 'X')
def cond(*rows): return ('or', [('and', list(r)) for r in rows])
IF = lambda *rows: ('if', cond(*rows))
EV = lambda subs, *whens: ('evaluate', subs, [list(w) for w in whens])
v = lambda e: ('v', e); T = ('t', True); c = lambda *r: ('c', cond(*r)); p = lambda *r: ('p', cond(*r)); TR = c([(1, '=', 1)]); N = None
D = dict(A=0, B=0, X=5, Y=5)
ROWS = [
 ('MUF-410', IF([(SH(), '=', 1)], [(N, N, 5)]), {}, 'S5 S5 yes'), ('MUF-410', IF([(SH(), '=', 5)], [(N, N, 1)]), {}, 'S5 yes'),
 ('MUF-411', IF([('A', '=', 1), (SH(), '=', 1)], [(N, N, 5)]), {}, 'S5 yes'), ('MUF-411', IF([('A', '=', 1), (SH(), '=', 1)], [(N, N, 5)]), {'A': 1}, 'S5 S5 yes'),
 ('MUF-412', IF([(AD(), '=', 1)], [(N, N, 10)]), {}, 'yes'), ('MUF-412', IF([('X', '=', 1)], [(N, N, AD())]), {}, 'no'),
 ('MUF-413', IF([(SH(), '=', 1)], [(N, '>', 4)]), {}, 'S5 S5 yes'),
 ('MUF-414', IF([(SH(), '=', 1)], [(N, N, SH('Y'))]), {}, 'refused'), ('MUF-414', IF([(SH(), '=', 1)], [(N, N, 'X')]), {}, 'refused'), ('MUF-414', IF([('X', '=', 1)], [(N, N, CH())]), {}, 'refused'),
 ('MUF-414', IF([(AD('X', 'X'), '=', 1)], [(N, N, SH('Y'))]), {}, 'S5 no'),
 ('MUF-415', IF([('X', '=', 5), (CH(), '>', 0)]), {}, 'C yes'), ('MUF-415', IF([('A', '=', 2), (SH(), '=', 1)], [('B', '=', 'B')]), {}, 'yes'),
 ('MUF-416', EV([v(HALF())], [v(2)], [v(SH('Y'))], [v(2.5)]), {}, 'S5 2'),
 ('MUF-417', EV([v('X')], [v(CH())], [v(3)], [v(5)]), {}, 'refused'), ('MUF-417', EV([v(AD())], [v(CH())], [v(8)], [v(10)]), {}, 'refused'),
 ('MUF-417', EV([c([('X', '=', 5)])], [c([(CH(), '=', 1)])], [TR]), {}, 'refused'), ('MUF-417', EV([v('X'), T], [v(5), c([(CH(), '=', 7)])]), {}, 'C 0'),
 ('MUF-417', EV([T, v('X')], [c([(CH(), '=', 7)]), v(5)]), {}, 'refused'), ('MUF-417', EV([v('X')], [v(AD())], [v(5)]), {}, '1'),
 ('MUF-418', EV([v('X'), v(CH())], [v(5), v(7)]), {}, 'refused'), ('MUF-418', EV([v(CH())], [v(('+', 'X', 2))]), {}, 'refused'),
 ('MUF-418', EV([v(CH()), v('X')], [v(7), v(3)]), {}, 'C 0'),
 ('MUF-419', EV([v(CO())], [v(('+', CO(), -1))]), {}, 'refused'), ('MUF-419', EV([v('A'), v(SH())], [v(CO()), v(5)]), {}, 'refused'), ('MUF-419', EV([v(SH()), v(5)], [v(5), v(SH('Y'))]), {}, 'S5 S5 0'),
 ('MUF-420', EV([v('A'), v('B')], [v(1), v(SH())]), {}, 'stops'), ('MUF-420', EV([v('A'), v(SH())], [v(1), v(5)]), {}, 'S5 stops'), ('MUF-420', EV([v('A'), v('B')], [v(1), v(AD())]), {}, 'none'), ('MUF-420', EV([v('A'), v(SH())], [v(0), v(5)]), {}, 'S5 0'),
 ('MUF-421', EV([v(SH())], [p([(N, '=', 1)], [(N, '=', 5)])]), {}, 'S5 S5 0'), ('MUF-421', EV([v(SH())], [p([(N, '=', 1)])], [p([(N, '=', 5)])]), {}, 'S5 S5 1'), ('MUF-421', EV([v(SH())], [p([(N, '>', 0)])]), {}, 'S5 0'),
 ('MUF-421', EV([v(SH())], [p([(N, '=', 1)])], [v(5)]), {}, 'refused'), ('MUF-421', EV([v(SH())], [v(5)], [p([(N, '=', 1)])]), {}, 'S5 0'),
 ('MUF-422', EV([v('A')], [v(0)], [p([(N, '=', SH())])]), {}, '0'), ('MUF-422', EV([v('A')], [p([(N, '=', 0)], [(N, N, SH())])]), {}, '0'), ('MUF-422', EV([v('A')], [p([(N, '=', SH())])], [p([(N, '=', SH('Y'))])]), {}, 'S5 S5 none'),
 ('MUF-424', EV([T], [c([(SH(), '=', 1)], [(N, N, 5)])]), {}, 'S5 S5 0'),
 ('MUF-083', EV([v(CO())], [v(5)], [v(2)]), {}, 'stops'), ('MUF-083', EV([c([('A', '=', 1), (SH(), '=', 5)])], [TR], [c([(1, '=', 2)])]), {}, 'stops'),
 ('MUF-080', IF([('A', '=', 1), (SH(), '=', 5)]), {}, 'no'), ('MUF-110', IF([('A', '=', 1)], [('B', '=', 1), (SH(), '=', 5)]), {}, 'no'), ('MUF-111', IF([('X', '=', 1)], [(N, N, SH('Y'))]), {}, 'S5 yes'),
 ('MUF-234', IF([('X', '=', 1), (CH(), '=', 7)]), {'X': 1}, 'C yes'), ('MUF-234', IF([(CH(), '=', 7), ('X', '=', 1)]), {'X': 1}, 'C no'), ('MUF-234', IF([(('+', CH(), 'X'), '=', 1)]), {'X': 1}, 'refused'),
 ('MUF-249', EV([T], [c([('A', '=', 1)])], [c([(SH(), '=', 5)])]), {'A': 1}, '0'), ('MUF-249', EV([T], [c([('A', '=', 1)])], [c([(SH(), '=', 5)])]), {'A': 2}, 'S5 1'), ('MUF-249', EV([c([('A', '=', 1), (SH(), '=', 5)])], [TR]), {'A': 1}, 'S5 0'),
 ('MUF-250', EV([v(AD())], [v(9)], [v(10)]), {}, '1'), ('MUF-250', EV([v(10)], [v(9)], [v(AD())]), {}, '1'),
 ('MUF-269', EV([v('A'), T], [('range', 1, SH()), c([(SH('Y'), '=', 5)])], [v(2), TR], [v(3), ('any',)]), {}, 'S5 none'), ('MUF-269', EV([v('A'), T], [('range', 1, SH()), c([(SH('Y'), '=', 5)])], [v(2), TR], [v(3), ('any',)]), {'A': 2}, 'S5 S5 0'),
 ('MUF-270', EV([v(CO())], [v(1)], [v(2)]), {}, '0'), ('MUF-287', EV([v('A')], [v(1)], [v(SH())]), {'A': 1}, 'stops'), ('MUF-287', EV([v('A')], [v(1)], [v(AD())]), {'A': 1}, '0'), ('MUF-293', EV([v('A')], [v(1)], [v(CH())]), {'A': 1}, 'stops'),
]
def told(kind, r, out):
    lines = [('S%d' % o[1] if o[0] == 'SHOW' else 'C') for o in out]
    end = ('yes' if r else 'no') if kind == 'if' else 'none' if r is None else str(r)
    return ' '.join(lines + [end])
bad = 0
for row, st, env, want in ROWS:
    env = {**D, **env}; pages = {told(st[0], r, o) for r, o, _ in m.pages(st, env)}; s = m.S(env)
    got = m.design(st, env)
    if got[0] == 'runs': g = told(st[0], *got[1][:2]); ok = g == want and pages == {want}
    elif got[0] == 'refused': g = 'refused'; ok = want == g
    else: g = 'stops'; ok = want.split()[-1] == g
    bad += not ok; print(f'{row}  {"ok " if ok else "BAD"}  design: {g} ({got[1] if got[0] != "runs" else "one outcome"})  row: {want}  pages: {sorted(pages)}')
print(f'{len(ROWS)} statements of the rows, {bad} against the rule or the pages')
print('Not run here, with the reason: MUF-071, 119, 425 (loops, SEARCH and the graph: the condition alone is what the model has); 251, 277, 283 (the gate, not changed); 108, 109 (no function); 285 (graph); 416 for characters, lengths and digits, 423 (descriptions of items: tried as plain statements in plain-main.log and on the branch in branch-561c85487a.log and -2.log)')
sys.exit(bad > 0)
