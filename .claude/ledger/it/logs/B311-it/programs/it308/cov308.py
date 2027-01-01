"""Case 371: run --coverage against coverage jacoco --record. usage: cov308.py <binary> <out>; JACOCO_LIB has jacocoagent.jar and jacococli.jar"""
import json, os, re, shutil, subprocess, sys
B, OUT = [os.path.abspath(a) for a in sys.argv[1:3]]
J = os.environ.get('JACOCO_LIB') or os.path.expanduser('~/ref/jacoco')
sys.argv = ['ways.py', B, B, OUT]
import ways; sys.modules['ways'] = ways
import cases308
def sh(c, d, **e): p = subprocess.run(c, cwd=d, env={**os.environ, **e}, stdin=subprocess.DEVNULL, capture_output=True, timeout=240); return p.returncode, p.stdout.decode('utf8', 'replace'), p.stderr.decode('utf8', 'replace')
def told(f):
    o = {}
    for p in json.load(open(f))['programs']:
        for k in ('procedures', 'statements', 'branches'):
            for e in p[k]: o[f"{e['position'].get('file', '')} {e.get('statement') or e.get('id') or ''} {e.get('case') or ''} {e['position']['line']}:{e['position']['column']}"] = e['count'] != 0
    return o
IDS = ('343-debug', '343-plain', '344-mixed', '348-unchecked', '350-IBM', '350-GC', '352-parameter', '353-sticky', '354-IBM', '356-unchecked') + (('354-MF', '353', '386') if 'T1135' in ways.HAS else ())
assert len(IDS) == (13 if 'T1135' in ways.HAS else 10)
good = 0
for id in IDS:
    c = next(c for c in ways.CASES if c['id'] == id); d = f'{OUT}/cov-{id}'; shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    for n, t in c['files'].items(): open(f'{d}/{n}', 'w').write(t)
    o, s = c['opts'], c['srcs']
    a = sh([B, 'java', '--classes', *o, '-o', 'classes', *s], d)
    r = sh([B, 'run', '--coverage=run.json', *o, *s], d)
    if not os.path.exists(d + '/run.json'): print(f'COV {id}: DIFF no run.json {r[2][:300]}'); continue
    rc = told(d + '/run.json')
    # Every debugging line which begins a statement: a place there, executed with the clause, and none without it.
    lines = {(n, i) for n, x in c['files'].items() if n.endswith('.cbl') for i, l in enumerate(x.split('\n'), 1) if re.match(r'      D    [A-Z]', l)}
    here = {}
    for w, n in rc.items(): m = re.match(r'(\S*) .* (\d+):\d+$', w); here.setdefault((os.path.basename(m[1]) or 'M.cbl', int(m[2])), []).append(n)
    has = {l for l in lines if any(here.get(l, []))} if 'debug' in id else {l for l in lines if l in here}
    line = 'debugging lines as expected' if has == (lines if 'debug' in id else set()) else f'DIFF debugging lines {sorted(lines)}, found {sorted(has)}, all {sorted(here)}'
    if a[0]: print(f'COV {id}: DIFF run {len(rc)} places, {sum(rc.values())} executed; no class: {a[2][:300]}'); continue
    for x in ('f.dat', 'stock.dat'):
        if os.path.exists(f'{d}/{x}'): os.remove(f'{d}/{x}')
    j = sh(['java', '-XX:-UsePerfData', f'-javaagent:{J}/jacocoagent.jar=destfile=j.exec', '-Dcobaltite.record=r.txt', '-cp', 'classes', 'M'], d)
    sh(['java', '-jar', J + '/jacococli.jar', 'report', 'j.exec', '--classfiles', 'classes', '--xml', 'j.xml'], d)
    k = sh([B, 'coverage', 'jacoco', 'j.xml', 'classes', '--record', 'r.txt', '-o', 'java.json', *o, *s], d)
    if not os.path.exists(d + '/java.json'): print(f'COV {id}: DIFF no java.json {j[2][:200]} {k[2][:300]}'); continue
    t = told(d + '/java.json'); wrong = [w for w in t if rc.get(w) != t[w]]
    # STOP RUN or GOBACK of each program has no Java code, and one edge of 353; what else is not told is lost.
    few = not rc or not sum(t.values()) or len(t) < len(rc) - 3
    want = c['over'].get('J', c['exp']); as_run = (r[0], r[1]) == (j[0], j[1]) == (ways.status(c, want), want['out'])  # the exit code by the table of ways.py: 255 for an error of the program in Micro Focus
    good_ = not wrong and not few and as_run and line == 'debugging lines as expected'; good += good_
    print(f"COV {id}: {line}; {'EQUAL' if good_ else 'DIFF'} told {len(t)} of {len(rc)}, executed {sum(t.values())}, wrong {wrong[:6]}, exits {r[0]} {j[0]}; {k[2][:200]!r}")

# Coverage of a source with a function of the user is refused before the run (MUF-248)
c = next(c for c in ways.CASES if c['id'] == '361-debug'); d = f'{OUT}/cov-function'; shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
for n, x in c['files'].items(): open(f'{d}/{n}', 'w').write(x)
r = sh([B, 'run', '--coverage=run.json', *c['opts'], *c['srcs']], d)
is_told = r[0] == 1 and not r[1] and [l for l in r[2].split('\n') if l] and all('not supported yet: the function SHOW with coverage; run it without coverage' in l for l in r[2].split('\n') if l)
print('COV 361-debug:', 'EQUAL' if is_told else 'DIFF', r[0], repr(r[1]), r[2][:200])
print(f'COV TOTAL {good + bool(is_told)} of {len(IDS) + 1} equal')
sys.exit(0 if is_told and good == len(IDS) else 1)
