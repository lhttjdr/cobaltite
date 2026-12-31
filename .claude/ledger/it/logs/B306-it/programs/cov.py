"""run --coverage against coverage jacoco --record, and the ODBC runs of 268, 270, 271. usage: cov.py <binary> <odbc binary> <out>"""
import json, os, shutil, subprocess, sys
B, Q, OUT = [os.path.abspath(a) for a in sys.argv[1:4]]
sys.argv = ['ways.py', B, B, OUT]
import ways, cases_b306 as mod_b, cases2 as mod_c
from cases_b306 import *
J = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'jacoco')
def sh(c, d, env): e = dict(os.environ); e.update(env); p = subprocess.run(c, cwd=d, env=e, stdin=subprocess.DEVNULL, capture_output=True, timeout=240); return p.returncode, p.stdout.decode('utf8', 'replace'), p.stderr.decode('utf8', 'replace')
def told(f):
    o = {}
    for p in json.load(open(f))['programs']:
        for k in ('procedures', 'statements', 'branches'):
            for e in p[k]: o[f"{e.get('id') or ''}{e.get('statement') or ''} {e.get('case') or ''} {e['position']['line']}:{e['position']['column']}"] = e['count'] != 0
    return o
def cov(id, files, src, opts, cls, env=None, toml=None, fmt=('--format', 'FREE')):
    d = f'{OUT}/cov-{id}'; shutil.rmtree(d, ignore_errors=True); os.makedirs(d); env = env or {}
    for n, t in {**files, src[0]: src[1]}.items(): os.makedirs(os.path.dirname(f'{d}/{n}') or d, exist_ok=True); open(f'{d}/{n}', 'w').write(t)
    o = opts.split() + list(fmt); inp = []
    if toml: open(d + '/in.toml', 'w').write(toml); inp = ['--input', 'in.toml']
    a = sh([B, 'java', '--classes', *o, '-o', 'classes', src[0]], d, env)
    if a[0]: print(f'COV {id}: no class: {a[2][:300]}'); return
    r = sh([B, 'run', '--coverage=run.json', *o, *inp, src[0]], d, env)
    for x in ('a/g.txt',):
        if os.path.exists(f'{d}/{x}'): os.remove(f'{d}/{x}')
    e2 = dict(env); 
    if toml: e2['COBALTITE_INPUT'] = 'in.toml'
    j = sh(['java', '-XX:-UsePerfData', f'-javaagent:{J}/jacocoagent.jar=destfile=j.exec', '-Dcobaltite.record=r.txt', '-cp', 'classes', cls], d, e2)
    x = sh(['java', '-jar', J + '/jacococli.jar', 'report', 'j.exec', '--classfiles', 'classes', '--xml', 'j.xml'], d, env)
    k = sh([B, 'coverage', 'jacoco', 'j.xml', 'classes', '--record', 'r.txt', '-o', 'java.json', *o, src[0]], d, env)
    try: t, c = told(d + '/java.json'), told(d + '/run.json')
    except Exception as ex: print(f'COV {id}: DIFF no result {ex} run={r} java={j[0], j[2][:300]} rep={x[2][:200]} cov={k[2][:300]}'); return
    wrong = [w for w in t if c.get(w) != t[w]]
    print(f"COV {id}: {'EQUAL' if not wrong and (r[0], r[1]) == (j[0], j[1]) else 'DIFF'} told {len(t)} of {len(c)} (0: {sum(not v for v in t.values())}, 1: {sum(t.values())}), wrong {wrong}; run exit {r[0]} java exit {j[0]} same output {r[1] == j[1]}; said {k[2][:300]!r}")
cov('287-ung', {}, ('M.cbl', SQLP), mod_b.UQ, 'M', toml=mod_b.AN); cov('287-default', {}, ('M.cbl', SQLP), '--dialect MF', 'M', toml=mod_b.AN)
cov('288-AVERAGE', {}, ('M.cbl', fn('MEAN(1 2 5)').replace('COMPUTE X =', 'COMPUTE X ROUNDED =')), '--dialect MF', 'M')
cov('288-ROOT-ung', {}, ('M.cbl', fn('SQRT(2)')), mod_b.UNG, 'M'); cov('288-ROOT', {}, ('M.cbl', fn('SQRT(2)')), '--dialect MF', 'M'); cov('288-SINE', {}, ('M.cbl', fn('SIN(1)')), mod_b.UNG, 'M')
cov('289', mod_c.FS, ('mfnames.cbl', mod_c.GF), mod_c.OC, 'Mfnames', env=mod_c.EN, fmt=())
for tag, a, e in (('F-only', '$F', {'F': 'x.txt'}), ('alone', '$', {}), ('cobdata', 'F', {'dd_F': 'a;b', 'COBDATA': 'cd'})): cov('289-' + tag, mod_c.FS, ('M.cbl', mod_c.mfo(a)), mod_c.OC, 'M', env=e)
s290 = next(c for c in ways.CASES if c['id'] == '290'); cov('290', {}, ('M.cbl', s290['files']['M.cbl']), '--dialect MF', 'M')
s = next(c for c in ways.CASES if c['id'] == '272d'); cov('290-NM', {}, ('M.cbl', s['files']['M.cbl']), '--dialect MF', 'M')
# ODBC
DB = 'format = 1\n[database]\nkind = "postgresql"\nconnect = "Driver={PostgreSQL Unicode};Server=localhost;Port=5432;Database=cobaltite"\n'
from cases2 import *
CON = q("CONNECT 'cobaltite' IDENTIFIED BY 'cobaltite'"); END = q('ROLLBACK') + q('CONNECT RESET')
MK = CON + q("CREATE PROCEDURE CBL_IT_P(IN A NUMERIC, OUT B NUMERIC)\nLANGUAGE SQL AS 'SELECT A + 6'") + q('CREATE TEMPORARY TABLE CBL_IT_T (K INTEGER)') + q('INSERT INTO CBL_IT_T VALUES (1), (2), (3), (4)')
F1, F2 = 'SELECT K INTO :NUM FROM CBL_IT_T ORDER BY K', 'SELECT K INTO :NUM FROM CBL_IT_T WHERE K <= 2 ORDER BY K'
prog = P('M', WD, MK + q('EXECSP CBL_IT_P (:AA, :B OUT)') + 'DISPLAY B\n' + q(F1) + SHOW + 'MOVE 2 TO AA\n' + q('CALL CBL_IT_P :AA, :B OUT') + 'DISPLAY B\nMOVE 0 TO NUM(1) NUM(2) NUM(3)\n' + q(F2) + SHOW + END, head='$SET SQL\n')
def odbc(id, src, opts, out, okay, err):
    d = f'{OUT}/odbc-{id}'; shutil.rmtree(d, ignore_errors=True); os.makedirs(d); open(d + '/M.cbl', 'w').write(src); open(d + '/in.toml', 'w').write(DB)
    r = sh([Q, 'run', *opts.split(), '--format', 'FREE', '--input', 'in.toml', 'M.cbl'], d, {})
    good = (r[0] == 0) == okay and r[1] == out and err in r[2]
    print(f"ODBC {id}: {'EQUAL' if good else 'DIFF'} exit {r[0]} out {r[1]!r} err {r[2][:500]!r}")
odbc('268', prog, '--dialect MF', mod_b.MORE, False, 'USQ086'); odbc('268-ung', prog, mod_b.UQ, mod_b.MORE + '+0000000000 00000 [ ] +0000000002 +0001+0002+0000\n', True, 'USQ086')
for n, st, it in (('select', 'SELECT K INTO :A FROM CBL_IT_NONE', 'A'), ('execsp', 'EXECSP CBL_IT_NONE (:A OUT)', 'A'), ('table', 'SELECT K INTO :FE FROM CBL_IT_NONE', 'FE')):
    odbc('270-' + n, P('M', CA + FT, 'DISPLAY "before"\n' + CON + q(st), head='$SET SQL\n'), mod_b.UQ, '', False, XF.format(it))
odbc('271', P('M', '', 'DISPLAY "before"\nCALL "S" USING "abc"', head='$SET SQL\n') + S('S', CA, CON + q('SELECT K INTO :P FROM CBL_IT_NONE'), link='01 P PIC X ANY LENGTH.\n', using='P'), mod_b.UQ, '', False, AQ)
