"""Case 370: two runs at once. usage: runs308.py <binary> <native lib> <out>
A run H has one relative file open by two SELECTs, G to read and F to write; other runs T, of each dialect, try it: while both are open, when F is
closed, and when both are. H is of GnuCOBOL, IBM and ISO 1985, each interpreted, compiled and in Java; the way of T goes round, so that beside H of each dialect
each dialect of T is tried in each way, state and mode."""
import os, shutil, subprocess, sys
BIN, LIB, OUT = [os.path.abspath(a) for a in sys.argv[1:4]]
sys.argv = ['ways.py', BIN, LIB, OUT]
import ways; sys.modules['ways'] = ways
from cases308 import F, P
R = '    SELECT {0} ASSIGN TO "s.dat" ORGANIZATION RELATIVE\n        ACCESS SEQUENTIAL FILE STATUS {1}.\n'
RF = 'FD {0}.\n01 {0}R PIC X(3).\n'
MAKE = '    OPEN OUTPUT F\n    MOVE "old" TO FR WRITE FR\n    CLOSE F\n'
H = F(P('H', '01 S PIC XX.\n01 W PIC X.\n', MAKE + '    OPEN INPUT G\n    OPEN I-O F\n    READ F\n    MOVE "new" TO FR REWRITE FR\n    DISPLAY "1 " S\n    ACCEPT W\n    CLOSE F\n    DISPLAY "2 " S\n    ACCEPT W\n    CLOSE G\n    DISPLAY "3 " S\n    ACCEPT W\n    STOP RUN.\n', env=R.format('F', 'S') + R.format('G', 'S'), fs=RF.format('F') + RF.format('G')))
def t(mode): return F(P('T', '01 S PIC XX.\n', f'    OPEN {mode} F\n    IF S NOT = "00"\n        DISPLAY S(1:1) WITH NO ADVANCING\n        IF S(2:1) = X"41" DISPLAY "/065"\n        ELSE DISPLAY S(2:1) END-IF\n        STOP RUN\n    END-IF\n    READ F\n    DISPLAY S " " FR\n    CLOSE F\n    STOP RUN.\n', env=R.format('F', 'S'), fs=RF.format('F')))
KEPT = {'GC': '61\n', 'IBM': '93\n', 'MF': '9/065\n', 'ISO:1985': None}
WAYS = 'rcJ'
def made(name, src, dialect, way):
    d = f'{OUT}/two/{name}-{dialect.replace(":", "")}-{way}'
    if not os.path.exists(d):
        os.makedirs(d); open(d + f'/{name}.cbl', 'w').write(src)
        o = ['--dialect', dialect, '--format', 'FIXED']
        c = [BIN, 'compile', *o, '--clang', ways.CLANG, '--native-lib', LIB, '-o', 'program', name + '.cbl'] if way == 'c' else [BIN, 'java', '--classes', *o, '-o', 'j', name + '.cbl'] if way == 'J' else None
        if c:
            p = subprocess.run(c, cwd=d, capture_output=True, text=True); assert p.returncode == 0, p.stderr
    return [d + '/program'] if way == 'c' else ['java', '-XX:-UsePerfData', '-XX:TieredStopAtLevel=1', '-cp', d + '/j', name] if way == 'J' else [BIN, 'run', '--dialect', dialect, '--format', 'FIXED', f'{d}/{name}.cbl']
runs = wrong = session = 0; tried = set()
def tries(at, folder, hold):
    global runs, wrong
    for i, (dialect, kept) in enumerate(KEPT.items()):
        for mode in ('INPUT', 'I-O'):
            way = WAYS[(session + at + i) % 3]
            p = subprocess.run(made_t(mode, dialect, way), cwd=folder, capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=60)
            free = at == 3 or at == 2 and mode == 'INPUT'
            if free: good = (p.returncode, p.stdout) == (0, '00 new\n')
            elif kept: good = (p.returncode, p.stdout) == (0, kept)
            else: good = p.returncode == 3 and not p.stdout and 'which another run has open: X3.23-1985 leaves the status for that to the implementor' in p.stderr
            runs += 1; tried.add((hold.split()[0], at, dialect, way, mode))
            if not good: wrong += 1; print(f'RUNS 370: DIFF H {hold}, state {at}, T {dialect} {way} {mode}: exit {p.returncode} {p.stdout!r} {p.stderr[:200]!r}')
def made_t(mode, dialect, way):
    name = {'INPUT': 'T1', 'I-O': 'T2'}[mode]
    return made(name, t(mode).replace('PROGRAM-ID. T.', f'PROGRAM-ID. {name}.').replace('END PROGRAM T.', f'END PROGRAM {name}.'), dialect, way)
for dialect in ('GC', 'IBM', 'ISO:1985'):
    for way in WAYS:
        for m in ('INPUT', 'I-O'): [made_t(m, x, w) for x in KEPT for w in WAYS]
        session += 1; h = made('H', H, dialect, way); folder = f'{OUT}/two/data-{dialect.replace(":", "")}-{way}'; os.makedirs(folder)
        p = subprocess.Popen(h, cwd=folder, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        for at in (1, 2, 3):
            said = p.stdout.readline()
            if said != f'{at} 00\n': wrong += 1; print(f'RUNS 370: DIFF H {dialect} {way}: {said!r} {p.stderr.read()[:300] if not said else ""}'); break
            tries(at, folder, f'{dialect} {way}')
            p.stdin.write('x\n'); p.stdin.flush()
        p.stdin.close(); code = p.wait(30)
        left = sorted(os.listdir(folder))
        if code or left != ['s.dat']: wrong += 1; print(f'RUNS 370: DIFF H {dialect} {way}: exit {code}, files {left}')
# Each dialect of T in each way, state and mode beside H of each dialect: 3 x 3 x 4 x 3 x 2.
is_good = not wrong and runs == len(tried) == 216
print(f"RUNS 370: {'EQUAL' if is_good else 'DIFF'} {runs} runs beside 9, {len(tried)} different ones, expected 216, {wrong} wrong")
sys.exit(0 if is_good else 1)
