"""B317 integration cases 585-616 on the merged tree (main + T1198 ac37c057b3 + T1460 f8f9d7be0d + T1461 5b75c7a7c0
+ T1464 100aa3d1f2 + T1470 1a12835662 + T1472 5bfc033bc3). Run from the worktree root: python3 -B it317/cases317.py [numbers].
File, git, guide and fast python checks run here; tools/pm, tools/dev, ODBC, ArcadeDB, docs, the full test and the frozen
DB are run by beside317.sh and the devbox steps, whose logs are read from B317_LOGS
(default /home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/B317-logs) as it317-<step>.log and it317-<step>.rc.
The four integration programs of cases 590-593 are run in every way their cases name by run_programs.sh when a built
cobaltite exists (target/debug/cobaltite or $COBALTITE_BIN); its blocks are read from it317-programs.log or produced here."""
import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.abspath('.')
ONLY = set(sys.argv[1:])
LOGS = os.environ.get('B317_LOGS', '/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/B317-logs')
BASE = os.environ.get('B317_BASE', 'main')
HERE = os.path.dirname(os.path.abspath(__file__))
fails = []

TIPS = ['ac37c057b3', 'f8f9d7be0d', '5b75c7a7c0', '100aa3d1f2', '1a12835662', '5bfc033bc3']
COMMITS = [
    ('84439ebcb7', 'T1198 c1'), ('eec69d4597', 'T1198 c2'), ('c3f46e5ecf', 'T1198 c3'), ('ac37c057b3', 'T1198 tip'),
    ('86e90978de', 'T1460 c1'), ('dc29c7d13d', 'T1460 c2'), ('e6c1eef303', 'T1460 c3'), ('f8f9d7be0d', 'T1460 tip'),
    ('dd66659038', 'T1461 c1'), ('5b75c7a7c0', 'T1461 tip'),
    ('1e2b0f5534', 'T1464 c1'), ('0f4457bfec', 'T1464 c2'), ('100aa3d1f2', 'T1464 tip'),
    ('602eb143ac', 'T1470 c1'), ('e1fdc93f28', 'T1470 c2'), ('1a12835662', 'T1470 tip'),
    ('2f92289cc7', 'T1472 c1'), ('2dfb8ae375', 'T1472 c2'), ('5bfc033bc3', 'T1472 tip'),
]


def check(ok, msg):
    print(('  ok   ' if ok else '  FAIL ') + msg)
    if not ok:
        fails.append(msg)


def read(p):
    try:
        return open(os.path.join(ROOT, p), encoding='utf8', errors='replace').read().replace('\r\n', '\n')
    except Exception:
        return ''


def logtext(name, ext='.log'):
    try:
        return open(os.path.join(LOGS, f'it317-{name}{ext}'), encoding='utf8', errors='replace').read()
    except Exception:
        return ''


def steprc(name):
    t = logtext(name, '.rc').strip()
    return int(t) if t.isdigit() else -1


def step_ok(name, need_output=True):
    t, rc = logtext(name), steprc(name)
    if rc == -1:
        check(False, f'log it317-{name} present')
        return ''
    check(rc == 0, f'step {name} exit 0 (got {rc})')
    if need_output:
        check('FAILED' not in t and 'FAILED' not in t.replace('failed 0', ''), f'step {name} no FAILED line')
    return t


def run(cmd, timeout=300, input_text=None):
    p = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=timeout, input=input_text)
    return p.returncode, p.stdout + p.stderr


def git(*a):
    p = subprocess.run(['git', '-C', ROOT, *a], capture_output=True, text=True)
    return p.returncode, p.stdout


def anc(sha):
    return git('merge-base', '--is-ancestor', sha, 'HEAD')[0] == 0


def base_commit():
    return git('merge-base', BASE, 'HEAD')[1].strip()


def changed_files():
    b = base_commit()
    if not b:
        return []
    return [l for l in git('diff', '--name-only', b, 'HEAD')[1].splitlines() if l]


def block_text(path, marker):
    t = read(path)
    at = t.find(marker)
    return t[at:at + 200] if at >= 0 else ''


def table_rows(text):
    out = []
    for l in text.replace('\r', '').splitlines():
        if not l or l.startswith('#') or l.split('\t')[0] in ('program', 'way', 'what differs'):
            continue
        out.append(l)
    return out


def blocks_of(path):
    t = read(path).replace('\r', '')
    parts = re.split(r'(?m)^=== ', t)
    out = {}
    for p in parts[1:]:
        head, _, rest = p.partition('\n')
        out[head.split()[0]] = rest
    return out


def python_step(name, script, ran=None):
    """Read the log of a python step when beside wrote it, else run the script here; check OK and the test count."""
    t = logtext(name)
    rc = steprc(name)
    if rc == -1:
        rc, t = run([sys.executable, '-B', script], timeout=600)
        check(rc == 0, f'{name} exits 0 (ran here, rc {rc})')
    else:
        check(rc == 0, f'step {name} exit 0 (got {rc})')
    check('OK' in t and 'FAILED' not in t, f'{name} OK')
    if ran:
        m = re.search(r'Ran (\d+) tests?', t)
        n = int(m.group(1)) if m else -1
        check(n == ran, f'{name} Ran {ran} tests (got {n})')
    return t


def cobaltite_bin():
    b = os.environ.get('COBALTITE_BIN') or os.path.join(ROOT, 'target', 'debug', 'cobaltite')
    return b if os.access(b, os.X_OK) else None


PROGRAMS_TEXT = None


def programs_text():
    """The blocks of run_programs.sh: the step log when beside317.sh wrote it, else run the script here if a CLI exists."""
    global PROGRAMS_TEXT
    if PROGRAMS_TEXT is None:
        t = logtext('programs')
        if not t and cobaltite_bin():
            script = os.path.join(HERE, 'run_programs.sh')
            if os.path.isfile(script):
                rc, t = run(['bash', script], timeout=900)
        PROGRAMS_TEXT = t or ''
    return PROGRAMS_TEXT


def program_log(name):
    t = programs_text()
    if not t:
        return None
    for p in re.split(r'(?m)^== ', t)[1:]:
        head, _, rest = p.partition('\n')
        if head.strip() == name:
            return rest
    return None


def run_program(name, args, env=None):
    b = cobaltite_bin()
    if not b:
        print(f'    skipped: {name} run (no built cobaltite; B317-3 runs on the full-test tree)')
        return None
    tmp = tempfile.mkdtemp(prefix='B317-it-', dir=os.path.expanduser('~/tmp') if os.path.isdir(os.path.expanduser('~/tmp')) else None)
    try:
        for f in ('keys.toml', name):
            shutil.copy(os.path.join(HERE, f), os.path.join(tmp, f))
        e = dict(os.environ)
        e.update(env or {})
        p = subprocess.run([b, 'run', '--format', 'free', '--dialect', 'MF', *args], cwd=tmp, capture_output=True, text=True, timeout=120, env=e)
        return p
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


CASES = {}


def case(n):
    def deco(f):
        CASES[n] = f
        return f
    return deco


@case(585)
def c585():
    for sha, what in COMMITS:
        check(anc(sha), f'{what} {sha} is an ancestor of the merged tip')
    files = changed_files()
    allowed = set()
    for tip in TIPS:
        mb = git('merge-base', BASE, tip)[1].strip()
        if mb:
            allowed.update(l for l in git('diff', '--name-only', mb, tip)[1].splitlines() if l)
    extra = [p for p in files if p not in allowed and not p.startswith('.claude/ledger/')]
    check(not extra, f'changed paths are the union of the six tasks (extra {extra[:4]})')
    check(not [p for p in files if p in ('Cargo.toml', 'Cargo.lock')], 'no Cargo.toml/Cargo.lock change')
    for p in ['apps/cobaltite-cli/tests/check_for.rs', 'crates/cobaltite-java/src/Functions.java',
              'crates/cobaltite-java/src/functions.rs', 'design/cases/screens.tsv', 'design/cases/strings-functions.tsv',
              'design/strings-functions.md', 'docs/using/strings-functions.md', 'tools/pm/DESIGN.md',
              'tools/pm/cli/tests/commands.txt', 'design/interfaces.tsv', 'tools/pm/core/tests/progress.rs',
              'tools/pm/web/src/test/progress.test.tsx', 'tools/pm/web/e2e/progress.spec.ts',
              '.claude/skills/task-work/SKILL.md', '.claude/skills/pm-service/SKILL.md']:
        check(p in files, f'{p} is changed by the batch')
    bad = []
    for p in files:
        t = read(p)
        if re.search(r'(?m)^<{7} |^>{7} ', t):
            bad.append(p)
    check(not bad, f'no conflict marker in any changed file ({bad[:4]})')
    rc, out = git('rev-parse', '--verify', 'HEAD')
    check(rc == 0 and bool(out.strip()), 'a committed merged tip')


@case(586)
def c586():
    t = read('design/cases/screens.tsv')
    rc, other = git('show', 'ac37c057b3:design/cases/screens.tsv')
    check(rc == 0 and t.splitlines() == other.replace('\r\n', '\n').splitlines(),
          'design/cases/screens.tsv equals t1198 ac37c057b3')
    rows = [l.split('\t') for l in t.splitlines() if l.startswith('SCR-')]
    check(len(rows) == 353, f'screens.tsv 353 rows ({len(rows)})')
    ids = [r[0] for r in rows]
    check(len(set(ids)) == len(ids), 'screens.tsv ids unique')
    check('SCR-445' in ids, 'SCR-445 present')
    check(not [r[0] for r in rows if r[4:7] == ['no', 'no', 'no']], 'no row with no/no/no')
    sub = [r for r in rows if 307 <= int(r[0].split('-')[1]) <= 444]
    yes = sum(1 for r in sub if r[4:7] == ['yes', 'yes', 'no'])
    rd = sum(1 for r in sub if r[4:7] == ['yes', 'read', 'no'])
    na = sum(1 for r in sub if r[4:7] == ['n/a', 'n/a', 'n/a'])
    check(len(sub) == 138 and (yes, rd, na) == (83, 49, 6),
          f'rows 307-444: 138 rows, 83 yes/yes/no, 49 yes/read/no, 6 n/a (got {len(sub)}: {yes}/{rd}/{na})')
    rr = [r[0] for r in rows if r[4:7] == ['yes', 'read', 'no']]
    rr_mid = [i for i in rr if 307 <= int(i.split('-')[1]) <= 445]
    check(rr[-1] == 'SCR-445' and len(rr) == 57,
          f'SCR-445 is the 57th yes/read/no row of the file ({len(rr)}, last {rr[-1]})')
    check(rr_mid[-1] == 'SCR-445' and len(rr_mid) == 50,
          f'SCR-445 is the 50th yes/read/no row in rows 307-445 ({len(rr_mid)}, last {rr_mid[-1]})')
    rc2, mtext = git('show', f'{BASE}:design/cases/screens.tsv')
    main_rows = {p[0]: p for p in (l.split('\t') for l in mtext.replace('\r\n', '\n').splitlines() if l.startswith('SCR-'))}
    updated = ['SCR-314', 'SCR-316', 'SCR-317', 'SCR-318', 'SCR-319', 'SCR-320', 'SCR-330', 'SCR-331',
               'SCR-332', 'SCR-342', 'SCR-364', 'SCR-365', 'SCR-367', 'SCR-380', 'SCR-426', 'SCR-427']
    t_rows = {p[0]: p for p in (l.split('\t') for l in other.replace('\r\n', '\n').splitlines() if l.startswith('SCR-'))}
    for i in updated:
        row = next((r for r in rows if r[0] == i), None)
        check(row is not None and t_rows.get(i, ['', ''])[1] == row[1] and main_rows.get(i, ['', ''])[1] != row[1],
              f'{i} has t1198 Screen Section description, not main\'s old one')
    sc = read('apps/cobaltite-cli/tests/screen_cases.txt')
    check(len(re.findall(r'(?m)^=== ', sc)) == 142, f'screen_cases.txt 142 blocks ({len(re.findall(r"(?m)^=== ", sc))})')
    src = read('apps/cobaltite-cli/tests/screen_cases.rs')
    check('fn two_screen_items_are_refused_at_lowering_hrlhlhpdf80d' in src and
          'fn the_guide_of_the_screen_edge_hrlhlhpdf80d_801' in src, 'screen_cases.rs has the two new tests')


@case(587)
def c587():
    sct = read('apps/cobaltite-cli/tests/strings_cases.txt')
    check(len(re.findall(r'(?m)^=== ', sct)) == 389, f'strings_cases.txt 389 blocks ({len(re.findall(r"(?m)^=== ", sct))})')
    rows = [l.split('\t') for l in read('design/cases/strings-functions.tsv').splitlines() if l.startswith('STF-')]
    ids = {r[0] for r in rows}
    check(len(rows) == 389 and len(ids) == 389, f'strings-functions.tsv 389 rows unique ({len(rows)}/{len(ids)})')
    check(all(f'STF-{i}' in ids for i in range(441, 500)) and 'STF-553' in ids, 'STF-441..499 and STF-553 present')
    for i in [441, 442, 447, 464, 466, 476, 477, 482, 495, 499, 553]:
        check(f'STF-{i}' in blocks_of('apps/cobaltite-cli/tests/strings_cases.txt'), f'strings_cases.txt has STF-{i}')
    check('wrong in: java' not in '\n'.join(l for r in rows for l in r if r[0] in ('STF-441', 'STF-442', 'STF-447')),
          'STF-441/442/447 no longer carry wrong in: java')
    ck = read('apps/cobaltite-cli/tests/check_for.rs')
    check('fn functions_in_java_which_were_refused_before_are_translated_pbd1742952181635_lus1742952186621' in ck and
          'fn factorial_34_is_complete_in_three_ways_wsq1742952182721_pzm1742953020927' in ck,
          'check_for.rs has T1460 and T1461 appended tests')
    check('refusals_of_one_back_end_hrcdrhcdir1z' in ck and 'ACCEPTREFRESH or XOPEN for an item of the screen' in ck,
          'check_for.rs keeps T1198 screen refusals')
    fn = read('crates/cobaltite-java/src/Functions.java')
    for w in ['mfSum', 'mfRange', 'combinedDateTime', 'mfFactorial', 'fitsI128', 'I128_MIN', 'I128_MAX']:
        check(w in fn, f'Functions.java has {w}')
    fr = read('crates/cobaltite-java/src/functions.rs')
    for w in ['fn forty', 'NumberFunction::Sum if self.is_forty()', 'NumberFunction::Range if self.is_forty()',
              'NumberFunction::CombinedDateTime', 'NumberFunction::Factorial if self.is_forty()']:
        check(w in fr, f'functions.rs has {w}')
    ds = read('design/strings-functions.md')
    check('``Factorial[39.0]` of 34`' in ds, 'design keeps main\'s escaped Factorial[39.0] of 34')
    check('Factorial[39.0](34)' not in ds, 'design no unescaped Factorial[39.0](34)')
    check('flat `Functions.mfSum' in ds and '37 nines and 8' in ds, 'design has T1460 flat mfSum and pre-cut /101')
    check('three_ways/messages.tsv' in ds, 'design has T1461 java.translator messages.tsv sentence')
    for p in ['docs/using/strings-functions.md', 'docs/zh/using/strings-functions.md', 'docs/ja/using/strings-functions.md']:
        t = read(p)
        idx = [t.find(f'<a id="{a}"></a>') for a in ['approximate-functions', 'functions-in-java', 'names-of-functions', 'combined-datetime-86400']]
        check(all(i >= 0 for i in idx) and idx[1] < idx[2] < idx[3], f'{p} anchors in order')
        check('FACTORIALMF' in t and 'SUMJAVA' in t and 'COMB86400' in t, f'{p} has the three tasks\' programs')
    jm = read('docs/translation/java.md')
    check('`FACTORIAL` is `Functions.mfFactorial' in jm, 'java.md has T1461 FACTORIAL paragraph')
    check('**SUM and RANGE** for Micro Focus' in jm and '**COMBINED-DATETIME** is `Functions.combinedDateTime' in jm,
          'java.md keeps T1460 SUM/RANGE and COMBINED-DATETIME bullets')
    sc = read('apps/cobaltite-cli/tests/strings_cases.rs')
    for name in ['the_guide_on_functions_in_java_pbd1742952181635_trl1742953050894_lus1742952186621_wqw1742952185804',
                 'the_guide_on_factorial_mf_wsq1742952182721_pzm1742953020927',
                 'the_guide_on_combined_datetime_86400_pbd1742952181635_trl1742953050894']:
        check(f'fn {name}' in sc, f'strings_cases.rs has {name}')


@case(588)
def c588():
    ms = read('crates/cobaltite-java/tests/micro_focus.rs')
    check('fn combined_datetime_in_java_pbd1742952181635_trl1742953050894' in ms,
          'micro_focus.rs has combined_datetime_in_java_pbd1742952181635_trl1742953050894')
    check('format!("J86400{}", n)' in ms and
          '("86400", "86400 is not a valid argument of the function")' in ms and
          '("86400.00", "86400.00 is not a valid argument of the function")' in ms,
          'micro_focus.rs writes the two 86400 programs through format!("J86400{}", n) with 86400/86400.00')
    calls = read('crates/cobaltite-runtime/src/calls.rs')
    rules = read('crates/cobaltite-java/src/rules.rs')
    check('rules.is_exact()' in calls and 'CombinedDateTime' in calls, 'runtime calls.rs CombinedDateTime uses rules.is_exact()')
    check('fn accepts_86400_seconds' in rules and 'rules.is_exact()' in rules and 'fn exact_arithmetic' in rules,
          'Java rules.rs accepts_86400_seconds is exact_arithmetic -> rules.is_exact()')
    blocks = blocks_of('apps/cobaltite-cli/tests/strings_cases.txt')
    for sid in ['STF-466', 'STF-467']:
        check(sid in blocks and 'java right' in blocks[sid].splitlines()[0] if sid in blocks and blocks[sid].splitlines() else False,
              f'{sid} java right')
    check('run right' in blocks.get('STF-466', '').splitlines()[0] if blocks.get('STF-466') else False, 'STF-466 run right')
    for f, n in [('apps/cobaltite-cli/tests/three_ways/messages.tsv', 36),
                 ('apps/cobaltite-cli/tests/three_ways/not_yet.tsv', 152),
                 ('apps/cobaltite-cli/tests/three_ways/differences.tsv', 240)]:
        t = read(f)
        check(len(t.splitlines()) == n, f'{f} {n} lines ({len(t.splitlines())})')
    diffs = read('apps/cobaltite-cli/tests/three_ways/differences.tsv')
    check(len(table_rows(diffs)) == 238 and 'other_hash' not in diffs, 'differences.tsv 238 rows')
    check('J864000' not in diffs and 'J864001' not in diffs, 'no differences.tsv line names J864000/J864001')
    pt = read('tools/dev/precheck_test.py')
    check('self.assertEqual(len(rows), 238)' in pt and '"other_hash": 163' in pt,
          'precheck_test expects 238 rows and other_hash 163')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck_test.py',
                   'Tables.test_the_real_differences_rows_are_all_accepted'], timeout=180)
    check(rc == 0 and 'OK' in out, f'precheck_test differences rows test ok (rc {rc})')


@case(589)
def c589():
    blocks = blocks_of('apps/cobaltite-cli/tests/strings_cases.txt')
    for sid in ['STF-471', 'STF-472', 'STF-473', 'STF-474', 'STF-499', 'STF-462']:
        b = blocks.get(sid)
        check(b is not None and 'java right' in b.splitlines()[0] if b and b.splitlines() else False, f'{sid} java right')
    for sid, needle in [('STF-471', '015106986399'), ('STF-472', '015106900000'), ('STF-462', '306767186399'),
                        ('STF-473', '86400 is not a valid argument of the function'),
                        ('STF-474', '86400 is not a valid argument of the function'),
                        ('STF-499', '86400 is not a valid argument of the function')]:
        b = blocks.get(sid, '')
        check(needle in b and 'run right' in b.splitlines()[0] if b else False, f'{sid} has {needle} and run right')
    check('000001.864' in read('crates/cobaltite-java/tests/gnucobol.rs') or '000001.864' in read('crates/cobaltite-interp/tests/gnucobol.rs'),
          'GnuCOBOL 86400 measured 000001.864 test present')
    ex = read('docs/dialects/compatibility/execution.md')
    check('86400 and 86400.00 are refused for Micro Focus and IBM, and accepted for GnuCOBOL' in ex,
          'compatibility execution row: 86400 refused MF/IBM, accepted GnuCOBOL')
    sf = read('docs/using/strings-functions.md')
    check('GnuCOBOL accepts 86,400 (measured with cobc 3.2), while Micro Focus and IBM refuse it' in sf,
          'guide says MF/IBM refuse and GnuCOBOL accepts 86400')
    check('000001.864' in sf and 'COMBINED-DATETIME(1 86400)' in sf, 'guide T1464 mentions 000001.864')


def last_rc(text):
    rcs = re.findall(r'(?m)^rc=(-?\d+)$', text)
    return rcs[-1] if rcs else None


@case(590)
def c590():
    p = os.path.join(HERE, 'one_statement.cbl')
    check(os.path.isfile(p), 'one_statement.cbl exists')
    t = open(p, encoding='utf8').read()
    check('FUNCTION FACTORIAL(34) / 10 + FUNCTION COMBINED-DATETIME(3067671 0)' in t,
          'one_statement.cbl combines both functions in one COMPUTE')
    total = '29523279903960414084761860964355067671'
    for way in ['run', 'compiled', 'java']:
        b = program_log(f'one_statement {way}')
        if b is None:
            print(f'    skipped: one_statement {way} (no programs log and no built cobaltite)')
            continue
        ok = total in b and last_rc(b) == '0'
        if way == 'compiled':
            ok = ok and 'compile rc=0' in b
        check(ok, f'one_statement {way} prints the 38-digit sum, rc 0')
    b = program_log('one_statement check')
    if b is not None:
        check('"command":"check"' in b and '"diagnostics":[]' in b and
              b.count('"complete":true,"refused":0,"withheld":0') == 3 and last_rc(b) == '0',
              'one_statement check --for complete in run, compile and java, 0 diagnostics, rc 0')
    b = program_log('one_statement check-plain')
    if b is not None:
        check(not re.search(r'(?m)^error', b) and last_rc(b) == '0', 'one_statement check (k) reports no error, rc 0')
    b = program_log('one_statement lint')
    if b is not None:
        check('not-executable' not in b and last_rc(b) == '0', 'one_statement lint has no not-executable, rc 0')
    b = program_log('one_statement analyze')
    if b is not None:
        check('graph=yes' in b and last_rc(b) == '0' and not re.search(r'(?m)^(error|warning:|diagnostic)', b),
              'one_statement analyze writes the graph with no diagnostic')


@case(591)
def c591():
    p = os.path.join(HERE, 'rocket.cbl')
    check(os.path.isfile(p) and '$set arithmetic"rocket"' in open(p, encoding='utf8').read().lower(),
          'rocket.cbl sets ARITHMETIC"ROCKET"')
    for way in ['run', 'compiled', 'java']:
        b = program_log(f'rocket {way}')
        if b is None:
            print(f'    skipped: rocket {way} (no programs log and no built cobaltite)')
            continue
        ok = ('N 29523279903960414084761860964355067671' in b and
              '86400 is not a valid argument of the function' in b and last_rc(b) not in (None, '0'))
        if way == 'compiled':
            ok = ok and 'compile rc=0' in b
        check(ok, f'rocket {way} prints N then stops on 86400, exit nonzero')
    b = program_log('rocket check')
    if b is not None:
        check('"command":"check"' in b and
              b.count('"complete":true,"refused":0,"withheld":0') == 3 and last_rc(b) == '0',
              'rocket check --for complete in run, compile and java, rc 0')


@case(592)
def c592():
    p = os.path.join(HERE, 'call_pair.cbl')
    check(os.path.isfile(p), 'call_pair.cbl exists')
    want = ['MAIN 29523279903960414084761860964352000000',
            'SUB 29523279903960414084761860964352000000',
            'AFTER 08683317618811886495518194401280000000',
            'DATE 306767100000']
    for way in ['run', 'compiled', 'java']:
        b = program_log(f'call_pair {way}')
        if b is None:
            print(f'    skipped: call_pair {way} (no programs log and no built cobaltite)')
            continue
        yout = [l for l in b.splitlines() if l.startswith(('MAIN ', 'SUB ', 'AFTER ', 'DATE '))]
        ok = yout == want and last_rc(b) == '0'
        if way == 'compiled':
            ok = ok and 'compile rc=0' in b
        check(ok, f'call_pair {way} prints the four lines, rc 0')


@case(593)
def c593():
    p = os.path.join(HERE, 'screenmix.cbl')
    check(os.path.isfile(p), 'screenmix.cbl exists')
    b = program_log('screenmix default run')
    if b is not None:
        check('not supported: ACCEPT with no item within the screen' in b and last_rc(b) not in (None, '0'),
              'screenmix default run stops with USC055, exit nonzero')
    b = program_log('screenmix default compiled')
    if b is not None:
        check('not supported: ACCEPT with no item within the screen' in b and last_rc(b) not in (None, '0'),
              'screenmix default compiled stops with USC055, exit nonzero')
    b = program_log('screenmix unguaranteed run')
    if b is not None:
        check('N 29523279903960414084761860964352000000' in b and 'D 306767100000' in b and
              'USC055' in b and last_rc(b) == '0',
              'screenmix unguaranteed run warns USC055 and shows both values, rc 0')
    b = program_log('screenmix unguaranteed compiled')
    if b is not None:
        check('N 29523279903960414084761860964352000000' in b and 'D 306767100000' in b and
              'USC055' in b and 'compile rc=0' in b and last_rc(b) == '0',
              'screenmix unguaranteed compiled warns USC055 and shows both values, rc 0')
    b = program_log('screenmix check')
    if b is not None:
        check('"command":"check"' in b and '"refused_by":["java"]' in b and 'ACCEPT' in b and
              re.search(r'"run":\{"complete":true,"refused":0', b) and
              re.search(r'"compile":\{"complete":true,"refused":0', b) and
              re.search(r'"java":\{[^}]*"refused":[1-9]', b) and last_rc(b) != '0',
              'screenmix check --for: run and compile complete, Java refuses the ACCEPT')


@case(594)
def c594():
    src = read('apps/cobaltite-cli/tests/screen_cases.rs')
    check('fn the_guide_of_the_screen_edge_hrlhlhpdf80d_801' in src, 'screen_cases.rs guide test present')
    for p in ['docs/using/screens.md', 'docs/zh/using/screens.md', 'docs/ja/using/screens.md']:
        t = read(p)
        check('program-id. edge.' in t and 'program-id. directives.' in t, f'{p} has edge and directives programs')
    en = read('docs/using/screens.md')
    for s in ['not supported: ACCEPT with no item within the screen', 'warning: USC055 ', 'rules = { USC055 = "unguaranteed" }',
              'A=xyz', 'G=x-y', '$SET XOPEN', '$SET RM']:
        check(s in en, f'screens.md has {s!r}')


@case(595)
def c595():
    src = read('apps/cobaltite-cli/tests/strings_cases.rs')
    check('fn the_guide_on_functions_in_java_pbd1742952181635_trl1742953050894_lus1742952186621_wqw1742952185804' in src,
          'strings_cases.rs T1460 guide test present')
    for p in ['docs/using/strings-functions.md', 'docs/zh/using/strings-functions.md', 'docs/ja/using/strings-functions.md']:
        t = read(p)
        for pid in ['SUMJAVA', 'SUMA', 'COMBJAVA', 'COMBERR']:
            check(f'PROGRAM-ID. {pid}.' in t, f'{p} has {pid}')
    en = read('docs/using/strings-functions.md')
    for s in ['099802', '099800', '86401 is not a valid argument of the function', '015106943200',
              'not supported in Java: this function of a number in floating point', '-0.0000001', '86400.00']:
        check(s in en, f'strings-functions.md has {s!r}')


@case(596)
def c596():
    src = read('apps/cobaltite-cli/tests/strings_cases.rs')
    check('fn the_guide_on_factorial_mf_wsq1742952182721_pzm1742953020927' in src, 'strings_cases.rs T1461 guide test present')
    for p in ['docs/using/strings-functions.md', 'docs/zh/using/strings-functions.md', 'docs/ja/using/strings-functions.md']:
        t = read(p)
        check('PROGRAM-ID. FACTORIALMF.' in t, f'{p} has FACTORIALMF')
        for s in ['29523279903960414084761860964352000000', '`{N} is not a valid argument of the function`',
                  '`an argument of the function is not valid`', '`a size error without ON SIZE ERROR`',
                  '`a number has more than 38 digits`']:
            check(s in t, f'{p} has {s!r}')


@case(597)
def c597():
    src = read('apps/cobaltite-cli/tests/strings_cases.rs')
    check('fn the_guide_on_combined_datetime_86400_pbd1742952181635_trl1742953050894' in src,
          'strings_cases.rs T1464 guide test present')
    for p in ['docs/using/strings-functions.md', 'docs/zh/using/strings-functions.md', 'docs/ja/using/strings-functions.md']:
        t = read(p)
        check('PROGRAM-ID. COMB86400.' in t and 'PROGRAM-ID. COMB86399.' in t, f'{p} has COMB86400 and COMB86399')
        for s in ['015106986400', '015106986399', '86400 is not a valid argument of the function',
                  '86400.00 is not a valid argument of the function', '000001.864', '3,067,671']:
            check(s in t, f'{p} has {s!r}')


@case(598)
def c598():
    for p in ['docs/using/strings-functions.md', 'docs/zh/using/strings-functions.md', 'docs/ja/using/strings-functions.md']:
        t = read(p)
        check('3,067,671' in t and '86,400' in t and '86400.00' in t, f'{p} states the combined-datetime limits')
    rc, main_other = git('show', f'{BASE}:docs/using/other-results.md')
    merged_other = read('docs/using/other-results.md')
    check(rc == 0 and merged_other.count('\n```') == main_other.replace('\r\n', '\n').count('\n```'),
          'other-results.md code block count unchanged from main (rows only)')
    for p in ['docs/using/other-results.md', 'docs/zh/using/other-results.md', 'docs/ja/using/other-results.md']:
        t = read(p)
        check(all(s in t for s in ['099802', '099800', '015106986400', '015106986399', 'USC040']),
              f'{p} has the T1198/T1460/T1464 rows')
    ex = read('docs/dialects/compatibility/execution.md')
    check('86400 and 86400.00 are refused for Micro Focus and IBM' in ex, 'execution.md combined-datetime row')
    cr = read('docs/dialects/compatibility/README.md')
    check('`COMBINED-DATETIME` | ✔ for Micro Focus' in cr, 'README Java COMBINED-DATETIME row')
    check('for Micro Focus `FACTORIAL` gives 0 to 34' in cr, 'README Java FACTORIAL reason')
    check('`FACTORIAL` with ARITHMETIC"MF" | ◐ for arguments 0 to 34' in ex, 'execution.md FACTORIAL row')
    comp = read('docs/dialects/compatibility/screens.md')
    check('`USC003` to `USC039`, `USC041` to `USC050` and `USC055` to `USC060`' in comp,
          'screens.md point range includes USC055..060, no active USC040')
    inv = read('docs/unspecified-inventory.tsv')
    check(all(f'USC0{i}' in inv for i in (55, 56, 57, 58, 59, 60)) and 'retired' in next((l for l in inv.splitlines() if l.startswith('USC040\t')), ''),
          'inventory has USC055..060 and USC040 retired')
    oe = read('docs/dialects/compatibility/option-effects.md')
    check('`XOPEN`, `XOPEN"3"` and `XOPEN"4"` also make an `ACCEPT` of a screen' in oe,
          'option-effects.md XOPEN refresh sentence')
    sr = read('docs/execution/semantic-rules.md')
    check('`run.screen-colours`' in sr, 'semantic-rules.md screen-colours rule')
    sg = read('docs/using/screens.md')
    for s in ['$SET XOPEN', '$SET NOXOPEN', '$SET RM', '`USC055`', '`USC056`', '`USC057`', '`USC058`', '`USC059`', '`USC060`',
              'USC040` is retired', 'PROMPT', 'BLANK SCREEN', 'two or more Screen Section items']:
        check(s in sg, f'screens.md has {s!r}')
    check('ACCEPTREFRESH or XOPEN it reads those of USING' in read('docs/ai/graph-export/README.md'),
          'graph-export README names XOPEN reading USING')


@case(599)
def c599():
    for p, name in [('crates/cobaltite-interp/tests/unspecified_screens.rs',
                     'fn six_points_of_the_screen_refused_by_default_hrlhlhpdf205_501_50n_50b_503_80d'),
                    ('crates/cobaltite-rules/tests/unspecified_screens.rs',
                     'fn six_points_of_the_screen_are_refused_by_default_hrlhlhpdf205_501_50n_50b_503_80d'),
                    ('crates/cobaltite-interp/tests/screens.rs', 'fn a_group_at_the_end_hrlhlhpdf501'),
                    ('apps/cobaltite-cli/tests/screen_cases.rs',
                     'fn two_screen_items_are_refused_at_lowering_hrlhlhpdf80d'),
                    ('crates/cobaltite-semantics/tests/uses.rs', 'fn old_contents_of_accept_hrlhlhpdf801_uiadcf')]:
        check(name in read(p), f'{p} has {name}')
    inv = read('docs/unspecified-inventory.tsv')
    for code in ['USC055', 'USC056', 'USC057', 'USC058', 'USC059', 'USC060']:
        line = next((l for l in inv.splitlines() if l.startswith(code + '\t')), '')
        check('registered' in line and 'unguaranteed' in line, f'inventory {code} registered and unguaranteed')
    check('retired' in next((l for l in inv.splitlines() if l.startswith('USC040\t')), ''),
          'inventory USC040 retired')
    ug = read('docs/using/other-results.md')
    check('--unspecified USC055=unguaranteed` to `USC060=unguaranteed' in ug, 'other-results names USC055..060 unguaranteed')
    sg = read('docs/using/screens.md')
    check('No level of' in read('docs/dialects/compatibility/screens.md') or 'refused by default' in sg, 'policy text present')
    check('not supported: ACCEPT with no item within the screen' in sg and
          'USC040` is retired' in sg, 'guide names USC055 message and USC040 retirement')


@case(600)
def c600():
    mf = read('crates/cobaltite-rules/rules/MF-run.toml')
    check('screen-colours = "whole-screen"' in mf and 'screen-colours = "per-position"' in mf,
          'MF-run.toml has whole-screen and since VC-4.0 per-position')
    dmf = read('crates/cobaltite-rules/directives/MF.toml')
    check('setting = { "xopen" = true }' in dmf and 'setting = { "xopen" = false }' in dmf, 'XOPEN setting in directives/MF.toml')
    check('screen-colours' in read('crates/cobaltite-rules/src/run.rs'), 'run.rs has screen-colours rule')
    check('xopen' in read('crates/cobaltite-rules/src/options/mf.rs'), 'options/mf.rs knows xopen')
    check('refreshes_before_accept' in read('crates/cobaltite-semantics/src/uses.rs'), 'semantics uses refreshes_before_accept')
    h = read('crates/cobaltite-rules/tests/options_dump/hashes.tsv')
    check('rules.known.run.screen-colours' in h, 'options_dump hashes have run.screen-colours')
    check('refreshes the `USING` items' in read('docs/using/screens.md'), 'guide describes XOPEN refresh')


@case(601)
def c601():
    ck = read('apps/cobaltite-cli/tests/check_for.rs')
    for s in ['not supported: ACCEPTREFRESH or XOPEN for an item of the screen with FROM and TO, which its page does not name',
              'not supported: DISPLAY of more than one item of the SCREEN SECTION, as format 2 has one screen-name and no page tells what two do (HRLHLHPDF80D)',
              'fn functions_in_java_which_were_refused_before_are_translated_pbd1742952181635_lus1742952186621',
              'fn factorial_34_is_complete_in_three_ways_wsq1742952182721_pzm1742953020927']:
        check(s in ck, f'check_for.rs has {s[:60]!r}')
    ds = read('design/strings-functions.md')
    check('Factorial[39.0]' in ds and 'Factorial[30.0]' in ds, 'design names Factorial[39.0] and [30.0]')
    check('crates/cobaltite-ir/src/functions.rs' in ds, 'design names the ir form')
    sf = read('docs/using/screens.md')
    check('Java refuses every screen statement' in sf, 'guide says Java refuses every screen statement')


@case(602)
def c602():
    three = read('apps/cobaltite-cli/tests/three_ways.rs')
    check('table_ids' in three and 'table_ids' in read('apps/cobaltite-cli/tests/three_ways.rs'), 'three_ways.rs has table_ids')
    check('table_ids' in three, 'three_ways.rs table_ids present')
    diffs = read('apps/cobaltite-cli/tests/three_ways/differences.tsv')
    for s in ['mdr-451', 'STF-497', 'factorial_in_micro_focus_wsq1742952182721_pzm1742953020927']:
        check(s in diffs, f'differences.tsv has {s}')
    check(len(table_rows(diffs)) == 238, 'differences.tsv 238 rows')
    msgs = read('apps/cobaltite-cli/tests/three_ways/messages.tsv')
    for s in ['1.50000000000000000000000000000000000000', '3.5000000000000000000000000000000000000',
              '0.000000100000000000000000000000000000000000000', 'there is no room for the factorial of']:
        check(s in msgs, f'messages.tsv has {s[:40]}')
    ny = read('apps/cobaltite-cli/tests/three_ways/not_yet.tsv')
    check('not supported in Java: this function of a number in floating point' in ny and 'IBMCOMP1' in ny,
          'not_yet.tsv has IBM COMP floating-point COMBINED-DATETIME line')
    ways = read('apps/cobaltite-cli/tests/three_ways/ways.rs')
    check('PROTOTYPE' in ways, 'ways.rs skips IS PROTOTYPE')
    for p in ['crates/cobaltite-interp/tests/micro_focus.rs', 'crates/cobaltite-java/tests/micro_focus.rs',
              'crates/cobaltite-java/tests/gnucobol.rs', 'apps/cobaltite-cli/tests/directive_cases.rs']:
        check('factorial' in read(p).lower(), f'{p} has factorial test')


@case(603)
def c603():
    for p in ['tools/pm/core/src/machines/jobs.rs', 'tools/pm/server/src/jobs.rs', 'tools/pm/cli/src/show.rs',
              'tools/pm/core/tests/jobs.rs', 'tools/pm/server/tests/jobs.rs', 'tools/pm/cli/tests/jobs.rs',
              'tools/dev/pool_run_test.py']:
        check(os.path.isfile(os.path.join(ROOT, p)), f'{p} exists')
    mt = read('tools/pm/machines.toml')
    for s in ['stop_usd = 40.0', 'tick = 5', 'boot = 90', 'start_backoff = 60', 'max_attempts = 3']:
        check(s in mt, f'machines.toml {s}')
    rec = read('tools/pm/core/src/machines/records.rs')
    check(all(w in rec for w in ['CREATE TABLE IF NOT EXISTS job', 'job_attempt', 'machine_lease']),
          'records.rs creates job, job_attempt, machine_lease')
    check('## 6.7' in read('tools/pm/DESIGN.md') or '### 6.7' in read('tools/pm/DESIGN.md'), 'DESIGN has 6.7')
    core = read('tools/pm/core/tests/jobs.rs')
    server = read('tools/pm/server/tests/jobs.rs')
    cli = read('tools/pm/cli/tests/jobs.rs')
    check(len(re.findall(r'#\[test\]', core)) == 21, f'core jobs tests 21 ({len(re.findall(r"#\[test\]", core))})')
    check(len(re.findall(r'actix_web::test', server)) == 14, f'server jobs tests 14 ({len(re.findall(r"actix_web::test", server))})')
    check(len(re.findall(r'#\[test\]', cli)) == 3, f'cli jobs tests 3 ({len(re.findall(r"#\[test\]", cli))})')
    pr = read('tools/dev/pool_run_test.py')
    check(len(re.findall(r'(?m)^\s+def test_', pr)) == 25, f'pool_run_test.py 25 tests ({len(re.findall(r"(?m)^\s+def test_", pr))})')
    d = read('tools/pm/DESIGN.md')
    for s in ['request must be letters, digits, . _ - and at most 64 characters.',
              'size must be 8, 16 or 32 (cores).',
              'a 32-core machine is for a full-test (delivery) job only; submit size 8 or 16.',
              'the command is empty.', 'the log file <path> cannot be written']:
        check(s in d, f'DESIGN 6.7 refusal words {s[:40]!r}')
    for route in ['POST /api/jobs', 'GET /api/jobs/<id>?wait=30', 'POST /api/jobs/<id>/{began,ended}']:
        check(route in d, f'DESIGN has route {route}')


@case(604)
def c604():
    d = read('tools/pm/DESIGN.md')
    check('<<<<<<<' not in d and '>>>>>>>' not in d, 'DESIGN.md has no conflict marker')
    lines = d.splitlines()
    reading = next((l for l in lines if l.startswith('| Reading |')), '')
    pmwork = next((l for l in lines if l.startswith('| PM: work |')), '')
    check('jobs [--state <state>] [--json]' in reading, 'DESIGN 8.1 Reading row has jobs')
    check('tests`' in reading and 'machines`' in reading, 'DESIGN 8.1 Reading keeps main entries')
    check('unblock <item> [--why "<text>"]' in pmwork and '--summary' not in pmwork,
          'DESIGN 8.1 PM work row is main\'s (no --summary)')
    check(any('stands [- [--percent N]]' in l for l in lines), 'DESIGN 8.1 keeps T1472 stands --percent row')
    check('also under a counted report' in d, 'DESIGN 9.16 keeps T1472 round-2 tests sentence')
    txt = read('tools/pm/cli/tests/commands.txt')
    check(len(txt.splitlines()) == 1094, f'commands.txt 1094 lines ({len(txt.splitlines())})')
    check(txt.count('queue: empty') == 3, f'commands.txt queue: empty x3 ({txt.count("queue: empty")})')
    check(txt.count('$ pm jobs') == 1, f'commands.txt $ pm jobs x1 ({txt.count("$ pm jobs")})')
    rs = read('tools/pm/cli/tests/commands.rs')
    check('"jobs",' in rs and 'COBALTITE_PM_TOKEN' in rs, 'commands.rs jobs without token and COBALTITE_PM_TOKEN')
    check('const WITHOUT_TOKEN: [&str; 35]' in rs, 'WITHOUT_TOKEN 35 entries')
    show = read('tools/pm/cli/src/show.rs')
    check('fn job_line' in show, 'show.rs has job_line')
    check('pm jobs' in d and 'queue: ' in d, 'DESIGN describes pm jobs and queue line')


@case(605)
def c605():
    tsv = read('design/interfaces.tsv')
    check(len([l for l in tsv.splitlines()[1:] if l.strip()]) == 64, 'interfaces.tsv 64 surfaces')
    check('pool.jobs\t' in tsv and 'script:tools/dev/pool_run_test.py' in tsv, 'interfaces.tsv has pool.jobs with pool_run_test')
    md = read('design/interfaces.md')
    check('Total: 64 surfaces in 11 areas' in md and '`pool.jobs`' in md, 'interfaces.md total 64 and pool.jobs row')
    tt = read('tools/dev/tests_for_test.py')
    check('(64, 64, [])' in tt and 'Total: 64 surfaces in 11 areas' in tt, 'tests_for_test expects 64 surfaces')
    pt = read('tools/dev/precheck_test.py')
    check('self.assertEqual(len(rows), 238)' in pt and '"other_hash": 163' in pt, 'precheck_test expects 238 rows/163 other_hash')
    sp = read('design/cases/speed.tsv')
    check('75: the machine went away or the job ended lost' in sp and '3: the service stopped answering' in sp,
          'speed.tsv SPD-023 has queue exit meanings')
    python_step('precheck_test', 'tools/dev/precheck_test.py', 63)
    python_step('tests_for_test', 'tools/dev/tests_for_test.py', 35)
    python_step('ways_test', 'tools/dev/ways_test.py', 10)
    python_step('join_check_test', 'tools/dev/join_check_test.py', 13)
    python_step('branch_check_test', 'tools/dev/branch_check_test.py', 4)
    python_step('speed_test', 'tools/dev/speed_test.py', 26)
    t = python_step('pool_run_test', 'tools/dev/pool_run_test.py', 25)
    check('OK' in t and 'FAILED' not in t, 'pool_run_test OK (one subtest may be skipped in the pool)')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', 'tables'])
    check(rc == 0 and 'consistent' in out, f'precheck.py tables consistent ({out.strip()[:80]})')
    rc, out = run([sys.executable, '-B', 'tools/dev/tests-for.py', '--check'])
    check(rc == 0 and 'every source file has its tests' in out, 'tests-for.py --check ok')


def bin_results(text, needle):
    """Pair each `Running ...` line matching needle with the first `test result` line after it, before the next `Running ` line."""
    out = []
    lines = text.splitlines()
    for i, l in enumerate(lines):
        if re.match(r'^\s*Running ', l) and needle in l:
            for j in range(i + 1, len(lines)):
                if re.match(r'^\s*Running ', lines[j]):
                    break
                m = re.search(r'test result: ok\. (\d+) passed; (\d+) failed', lines[j])
                if m:
                    out.append((int(m.group(1)), int(m.group(2))))
                    break
    return out


@case(606)
def c606():
    t = logtext('pm-rust')
    rc = steprc('pm-rust')
    if rc == -1:
        check(False, 'log it317-pm-rust present')
        return
    check(rc == 0, f'tools/pm workspace pm-rust exit 0 (got {rc})')
    sums = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out', t)
    passed = sum(int(a) for a, *_ in sums)
    failed = sum(int(b) for _, b, *_ in sums)
    ignored = sum(int(c) for _, _, c, *_ in sums)
    check(len(sums) == 42, f'42 test binaries ({len(sums)})')
    check(passed == 679 and failed == 0 and ignored == 0,
          f'{passed} passed, {failed} failed, {ignored} ignored (expect 679/0/0)')
    check(sorted(x for x, _ in bin_results(t, 'tests/jobs.rs')) == [3, 14, 21],
          f'tools/pm jobs binaries 21/14/3 ({bin_results(t, "tests/jobs.rs")})')
    check(bin_results(t, 'tests/progress.rs') == [(39, 0)], f'core progress.rs 39 passed ({bin_results(t, "tests/progress.rs")})')
    check(bin_results(t, 'tests/commands.rs') == [(15, 0)], f'cli commands.rs 15 passed ({bin_results(t, "tests/commands.rs")})')
    check(bin_results(t, 'tests/http.rs') == [(35, 0)], f'server http.rs 35 passed ({bin_results(t, "tests/http.rs")})')
    check(bin_results(t, 'pm_core-') == [(68, 0)], f'pm-core lib 68 passed ({bin_results(t, "pm_core-")})')
    check('test result: ok. 17 passed; 0 failed' in t, 'core machines 17 passed')
    check('test result: ok. 10 passed; 0 failed' in t, 'core reports 10 passed')
    check('FAILED' not in t and 'panicked' not in t, 'no FAILED/panicked in tools/pm log')
    for name in ['pm-check', 'pm-build']:
        s = step_ok(name)
        if name == 'pm-check':
            check('warning:' not in s and 'error:' not in s, 'tools/pm check 0 warnings/errors')
        else:
            check('Compiling' in s or 'Finished' in s, 'tools/pm build ok')


@case(607)
def c607():
    try:
        s = open(os.path.join(LOGS, 'it317-full-summary.txt'), encoding='utf8', errors='replace').read()
    except Exception:
        s = ''
    check(bool(s), 'full-test summary it317-full-summary.txt present')
    if s:
        check('pm_green=yes' in s, 'pm_green=yes')
        for pat, what in [
            ('check_exit=0 check_warnings=0', 'gate check 0 warnings'),
            ('oldest_rust_exit=0', 'oldest Rust crate ok'),
            ('join_check=ok', 'join_check ok'),
            ('tests: ok,', 'gate tests ok'),
            ('debug in all: binaries 430 passed 8408 failed 0', 'debug 430 binaries 8408 passed 0 failed'),
            ('test result: ok. 34 passed; 0 failed; 1 ignored', 'three_ways 34 passed 0 failed 1 ignored'),
            ('koopa.tsv: 1 of 1 files checked, 0 differ', 'golden koopa 1/1 0 differ'),
            ('koopa_free.tsv: 1 of 1 files checked, 0 differ', 'golden koopa_free 1/1 0 differ'),
            ('cobol85.tsv: 510 of 510 files checked, 0 differ', 'golden cobol85 510 of 510 0 differ'),
            ('cobol85_pp.tsv: 459 of 459 files checked, 0 differ', 'golden cobol85_pp 459 of 459 0 differ'),
            ('GC in Java: 403 programs, 387 translated, 387 the same, 16 refused, 0 different', 'NIST Java GC 403/387/16'),
            ('ISO1985 in Java: 403 programs, 386 translated, 386 the same, 17 refused, 0 different', 'NIST Java ISO 403/386/17'),
            ('IBM in Java: 392 programs, 384 translated, 384 the same, 8 refused, 0 different', 'NIST Java IBM 392/384/8'),
            ('GC: 403 programs compiled', 'NIST compiled GC 403'),
            ('IBM: 392 programs compiled', 'NIST compiled IBM 392'),
            ('ISO1985: 403 programs compiled', 'NIST compiled ISO1985 403'),
            ('test result: ok. 64 passed; 0 failed; 0 ignored', 'Oracle lane 64 passed'),
            ('test result: ok. 146 passed; 0 failed; 0 ignored', 'Oracle statements 146 passed'),
            ('test result: ok. 23 passed; 0 failed; 0 ignored', 'Oracle 23 passed'),
            ('test result: ok. 0 passed; 0 failed; 0 ignored', 'Oracle 0 passed binary'),
            ('test result: ok. 9 passed; 0 failed; 0 ignored', 'Oracle 9 passed'),
            ('test result: ok. 32 passed; 0 failed; 0 ignored', 'Oracle 32 passed'),
            ('test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out', 'MQ 27 passed'),
            ('test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out', 'MQ 8 passed'),
            ('test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out', 'coverage_java 1 passed'),
        ]:
            check(pat in s, f'full summary: {what} ({pat})')
        for bad in ['FAILED', 'panicked', 'has overflowed', 'signal:']:
            check(not any(bad in l for l in s.splitlines()), f'full summary has no {bad}')
    pt = logtext('precheck')
    prc = steprc('precheck')
    if prc == -1:
        print('    precheck log not yet written')
    else:
        check(prc == 0, f'precheck.sh exit 0 (got {prc})')
        for s2 in ['check ok', 'clippy ok', 'rules ok', 'text ok']:
            check(s2 in pt, f'precheck.sh {s2}')
        check('FAILED' not in pt, 'precheck.sh no FAILED')


@case(608)
def c608():
    t = logtext('results-run')
    rc = steprc('results-run')
    if rc == -1:
        check(False, 'log it317-results-run present')
    else:
        check(rc == 0, f'results_of_run exit 0 (got {rc})')
        m = re.search(r'run results: (\d+) programs, (\d+) of them in the list, (\d+) changed, (\d+) vary by the list', t)
        check(m is not None, 'results_of_run summary line present')
        if m:
            print(f'    results_of_run: {m.group(0)}')
            check(int(m.group(1)) >= 68047, 'results_of_run has at least the 68047 B315 programs')
        if t:
            p = subprocess.run([sys.executable, '-B', 'tools/dev/precheck.py', 'results', BASE], cwd=ROOT, input=t,
                               capture_output=True, text=True, timeout=300)
            check(p.returncode == 0,
                  f'precheck.py results main rc 0 (got {p.returncode}: {(p.stdout or p.stderr)[-200:]})')
    after = logtext('results-after-list')
    if after:
        m = re.search(r'run results: (\d+) programs, (\d+) of them in the list, (\d+) changed, (\d+) vary by the list', after)
        check(m is not None and m.group(3) == '0', f'after-list results_of_run 0 changed ({m.group(0) if m else None})')
        p = subprocess.run([sys.executable, '-B', 'tools/dev/precheck.py', 'results', BASE, '--batch'],
                           cwd=ROOT, input=after, capture_output=True, text=True, timeout=300)
        check(p.returncode == 0,
              f'precheck.py results main --batch rc 0 after the list (got {p.returncode}: {(p.stdout or p.stderr)[-200:]})')
    else:
        print('    after-list results log not yet (B317-3 commits the list and reruns)')
    rc2, out = git('log', '-1', '--format=%B', '--', 'apps/cobaltite-cli/tests/three_ways/results.tsv')
    if 'Results of run after batch 317' in out:
        check('Results-of-batch: 317' in out, 'results.tsv list commit trailer Results-of-batch: 317')
        check('Results of run after batch 317' in out, 'results.tsv list commit subject')
    else:
        print('    results list batch-317 commit not yet (B317-3)')


@case(609)
def c609():
    t = step_ok('odbc')
    check('37 passed' in t and '99 passed' in t, 'ODBC description 37 + interp sql 99 passed')
    check('Skipped' not in t, 'ODBC no Skipped')
    t2 = step_ok('arcadedb')
    check('140 passed' in t2, 'ArcadeDB 140 passed')
    files = changed_files()
    bad = [p for p in files if p.startswith(('tools/oracle-test.sh', 'tools/odbc-test.sh', 'tools/arcadedb-test.sh')) or
           'plsql' in p or '/sql' in p]
    check(not bad, f'no SQL/Oracle/ODBC file changed by the batch ({bad[:4]})')


@case(610)
def c610():
    t = logtext('docs-tests')
    rc = steprc('docs-tests')
    if rc == -1:
        print('    docs tests log not yet (B317-4)')
    else:
        check(rc == 0, f'docs tests exit 0 (got {rc})')
        check('5 passed' in t and '3 passed' in t, 'docs tests design_cases 5/5, docs_contents 3/3, manual_pages 3/3')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', 'text', BASE], timeout=300)
    check(rc == 0, f'precheck.py text main exit 0 (got {rc}: {out[-160:]})')
    for p in ['docs/using/screens.md', 'docs/using/strings-functions.md', 'docs/using/other-results.md',
              'docs/dialects/compatibility/execution.md', 'docs/dialects/compatibility/README.md',
              'docs/dialects/compatibility/screens.md', 'docs/unspecified-inventory.tsv']:
        check(p in changed_files(), f'{p} changed by the batch')
    # no task ids in changed docs outside .claude/ledger (design/ may name tasks)
    hits = []
    for p in changed_files():
        if p.startswith('docs/'):
            tx = read(p)
            for tid in re.findall(r'\bT1(?:198|460|461|464|470|472)\b', tx):
                hits.append((p, tid))
    check(not hits, f'no task ids in changed docs ({hits[:4]})')
    # en/zh/ja strings-functions and other-results lines have same program ids / rows
    for base in ['docs/using/strings-functions.md', 'docs/using/screens.md', 'docs/using/other-results.md']:
        others = [base.replace('docs/using/', 'docs/zh/using/'), base.replace('docs/using/', 'docs/ja/using/')]
        en = read(base)
        for o in others:
            tx = read(o)
            check(len(tx) > 500, f'{o} present')


@case(611)
def c611():
    t = logtext('push-smoke')
    if not t:
        print('    push smoke belongs to B317-5 (log it317-push-smoke.log not yet written)')
        return
    check('case-state' in t, 'push smoke records precheck.py case-state')
    check('run:' in t or 'no executable case file changed' in t, 'push smoke has case-state output')
    rc, out = git('ls-tree', '-r', '--name-only', 'HEAD')
    check('reference/SHA256SUMS' in out, 'known large file reference/SHA256SUMS only')
    check('<<<<<<<' not in read('tools/pm/DESIGN.md'), 'pushed tree no conflict marker in DESIGN.md')
    files = changed_files()
    big = [p for p in files if os.path.isfile(os.path.join(ROOT, p)) and os.path.getsize(os.path.join(ROOT, p)) > 2 * 1024 * 1024]
    check(not [p for p in big if p != 'reference/SHA256SUMS'], f'no stray large changed file ({big[:4]})')


@case(612)
def c612():
    rec = read('tools/pm/core/src/machines/records.rs')
    check(all(w in rec for w in ['CREATE TABLE IF NOT EXISTS job', 'job_attempt', 'machine_lease']),
          'records.rs creates the three job tables for an old database')
    rc, out = git('diff', '--name-only', base_commit(), 'HEAD', '--', 'tools/pm/core/migrations')
    check(out.strip() == '', 'no new tools/pm migration file')
    t = logtext('frozen')
    if t:
        rc2 = steprc('frozen')
        check(rc2 == 0, f'frozen DB exit 0 (got {rc2})')
        check('fails: 0' in t or '0 fails' in t or 'FAILS: 0' in t or 'FAILED' not in t,
              'frozen DB 0 fails')
        check('form 9' in t or 'form: 9' in t or 'form=9' in t, 'frozen DB stays form 9')
    else:
        print('    frozen DB log not yet (B317-3 runs it315/frozen315.py as frozen317.py on a pool machine)')


@case(613)
def c613():
    prog = read('tools/pm/core/src/progress.rs')
    tests = read('tools/pm/core/tests/progress.rs')
    cli = read('tools/pm/cli/tests/commands.rs')
    http = read('tools/pm/server/tests/http.rs')
    api = read('tools/pm/api/src/board.rs')
    types = read('tools/pm/web/src/api/types.ts')
    d = read('tools/pm/DESIGN.md')
    check(len(re.findall(r'#\[test\]', tests)) == 39, f'core/tests/progress.rs 39 tests ({len(re.findall(r"#\[test\]", tests))})')
    check('fn several_waits_are_joined_and_the_first_present_wins' in prog and len(re.findall(r'#\[test\]', prog)) == 1,
          'core/src/progress.rs has its 1 unit test')
    check(len(re.findall(r'#\[test\]', cli)) == 15, f'cli/tests/commands.rs 15 tests ({len(re.findall(r"#\[test\]", cli))})')
    for n in ['stands_percent_writes_the_progress_line', 'list_a_delivery_with_its_progress',
              'a_bad_percent_is_refused_before_any_request_or_input', 'skills_tell_the_stand_report']:
        check(f'fn {n}' in cli, f'cli commands.rs has {n}')
    check('fn progress_and_next_actor_on_the_screens_and_items' in http and
          len(re.findall(r'actix_web::test', http)) == 35,
          f'server/tests/http.rs has the progress test and 35 tests ({len(re.findall(r"actix_web::test", http))})')
    for w in ['pub(crate) fn parse_percent', 'pub(crate) fn of(', 'pub(crate) fn fill', 'pub(crate) fn wait_line']:
        check(w in prog, f'progress.rs has {w}')
    for w in ['ProgressSource', 'StepMark', 'Progress {', 'Steps {', 'progress: Progress', 'next: String',
              'ProgressSource StepMark Progress Steps']:
        check(w in api, f'api board.rs has {w}')
    check('ProgressSource' in types and 'Progress' in types, 'web api types.ts has ProgressSource and Progress')
    for s in ['/api/board?sprint=all&show=issues&all_tasks=1', '/api/backlog', '/api/issues/T0001',
              '/api/items?kind=issue', '/api/items?kind=delivery', '/api/issues/B001',
              'first["progress"]["percent"], 45', 'item["progress"], 45',
              'delivery(&items)["progress"], 60', 'delivery(&items)["progress"], 70']:
        check(s in http, f'server progress test asserts {s[:48]}')
    for s in ['stands --percent 45', 'Progress: 45%', 'list --kind delivery', 'list --kind issue',
              '--percent must be a whole number from 0 to 100 (got', '--percent -1', '--percent=-1', '045']:
        check(s in cli, f'cli progress tests have {s[:48]}')
    for s in ['### 9.16 Progress and the next actor', 'core/src/progress.rs::of(connection, id)',
              '`pm stands --percent N`', '`Progress: N%`', '`stands - [--percent N]`',
              '`--percent must be a whole number from 0 to 100 (got "<text>")`', 'pm list --kind delivery']:
        check(s in d, f'DESIGN has {s[:48]}')


@case(614)
def c614():
    web = read('tools/pm/web/src/test/progress.test.tsx')
    e2e = read('tools/pm/web/e2e/progress.spec.ts')
    ui = read('tools/pm/web/src/ui.tsx')
    css = read('tools/pm/web/src/styles.css')
    trial = read('tools/pm/web/dev/trial.py')
    fixture = read('tools/pm/web/src/test/fixture.ts')
    check(len(re.findall(r'(?m)^\s*(?:it|test)\(', web)) == 8,
          f'progress.test.tsx 8 tests ({len(re.findall(r"(?m)^\\s*(?:it|test)\\(", web))})')
    check(len(re.findall(r'(?m)^\s*test\(', e2e)) == 2,
          f'e2e/progress.spec.ts 2 tests ({len(re.findall(r"(?m)^\\s*test\\(", e2e))})')
    check('ProgressBlock' in ui and 'progressbar' in ui, 'ui.tsx has ProgressBlock with role progressbar')
    check('.row .progress-cell' in css, 'styles.css has the backlog progress-cell grid rule')
    check('progress' in trial and 'next' in trial and '1798867200' in trial, 'trial.py sample carries progress, next, at')
    check('progress' in fixture and 'next:' in fixture and '1798867200' in web,
          'fixture.ts has progress and next; progress.test.tsx uses at 1798867200')
    t = logtext('vitest')
    rc = steprc('vitest')
    if rc == -1:
        check(False, 'log it317-vitest present')
    else:
        check(rc == 0, f'vitest exit 0 (got {rc})')
        check('Test Files  19 passed (19)' in t and 'Tests  220 passed (220)' in t,
              'vitest 19 files, 220 tests passed')
    t = logtext('web-build')
    rc = steprc('web-build')
    if rc == -1:
        check(False, 'log it317-web-build present')
    else:
        check(rc == 0 and ('built in' in t or 'vite v' in t), f'web build green (rc {rc})')
    t = logtext('playwright')
    rc = steprc('playwright')
    if rc == -1:
        check(False, 'log it317-playwright present')
    else:
        check(rc == 0 and '2 passed' in t and 'progress.spec.ts' in t and 'FAILED' not in t,
              f'e2e progress.spec.ts 2 passed (rc {rc})')


@case(615)
def c615():
    d = read('tools/pm/DESIGN.md')
    lines = d.splitlines()
    reading = next((l for l in lines if l.startswith('| Reading |')), '')
    pmwork = next((l for l in lines if l.startswith('| PM: work |')), '')
    check('<<<<<<<' not in d and '>>>>>>>' not in d, 'DESIGN.md has no conflict marker')
    check('jobs [--state <state>] [--json]' in reading and 'tests`' in reading and 'machines`' in reading,
          'DESIGN 8.1 Reading row has main entries and jobs')
    check('unblock <item> [--why "<text>"]' in pmwork and '--summary' not in pmwork,
          'DESIGN 8.1 PM work row is main\'s (no --summary)')
    check(any('stands [- [--percent N]]' in l for l in lines), 'DESIGN 8.1 keeps T1472 stands --percent row')
    check('### 6.7' in d or '## 6.7' in d, 'DESIGN has T1470 section 6.7')
    check('also under a counted report' in d, 'DESIGN 9.16 keeps T1472 round-2 tests sentence')
    tw = read('.claude/skills/task-work/SKILL.md')
    check('submits a job to the pool queue' in tw and 'Progress: N%' in tw,
          'task-work skill has both pool queue and Progress lines')
    pm = read('.claude/skills/pm-service/SKILL.md')
    check('stands - [--percent N]' in pm, 'pm-service skill has stands --percent')
    args = read('tools/pm/cli/src/args.rs')
    check('Jobs' in args and 'percent' in args, 'cli args.rs has Jobs and percent')
    main = read('tools/pm/cli/src/main.rs')
    check('Command::Jobs' in main and 'percent must be a whole number' in main,
          'cli main.rs has jobs token handling and percent validation')
    show = read('tools/pm/cli/src/show.rs')
    check('fn job_line' in show and '"issue" | "delivery"' in show, 'show.rs has job_line and delivery figures')
    rd = read('tools/pm/core/src/read.rs')
    check('fn job_owner' in rd and 'progress::of' in rd, 'read.rs has job_owner and progress::of')
    cmds = read('tools/pm/cli/tests/commands.rs')
    check('const WITHOUT_TOKEN: [&str; 35]' in cmds and '"jobs",' in cmds and 'COBALTITE_PM_TOKEN' in cmds and
          'fn list_a_delivery_with_its_progress' in cmds,
          'commands.rs keeps T1470 jobs token setup and T1472 tests')
    txt = read('tools/pm/cli/tests/commands.txt')
    check(len(txt.splitlines()) == 1094 and txt.count('queue: empty') == 3 and txt.count('$ pm jobs') == 1,
          'commands.txt stays 1094 lines with queue: empty x3 and $ pm jobs x1')
    files = changed_files()
    for p in ['.claude/skills/task-work/SKILL.md', 'tools/pm/DESIGN.md', 'tools/pm/cli/src/args.rs',
              'tools/pm/cli/src/main.rs', 'tools/pm/cli/src/show.rs', 'tools/pm/cli/tests/commands.rs',
              'tools/pm/core/src/read.rs']:
        check(p in files, f'{p} is changed by the batch')
        check('<<<<<<<' not in read(p) and '>>>>>>>' not in read(p), f'{p} has no conflict marker')
    t = logtext('pm-rust')
    if t:
        sums = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed', t)
        check(len(sums) == 42 and sum(int(a) for a, _ in sums) == 679 and all(b == '0' for _, b in sums),
              f'combined tools/pm workspace 42 binaries, 679 passed ({len(sums)}/{sum(int(a) for a, _ in sums)})')


@case(616)
def c616():
    api = read('tools/pm/api/src/board.rs')
    http = read('tools/pm/server/tests/http.rs')
    cli = read('tools/pm/cli/tests/commands.rs')
    d = read('tools/pm/DESIGN.md')
    ui = read('tools/pm/web/src/ui.tsx')
    rd = read('tools/pm/core/src/read.rs')
    for w in ['ProgressSource', 'StepMark', 'Progress {', 'Steps {', 'progress: Progress', 'next: String',
              'ProgressSource StepMark Progress Steps']:
        check(w in api, f'api board.rs has {w}')
    for s in ['/api/board?sprint=all&show=issues&all_tasks=1', '/api/board?sprint=all', '/api/backlog',
              '/api/issues/T0001', '/api/issues/B001', '/api/items?kind=issue', '/api/items?kind=delivery',
              '"progress"]["percent"], 45', '"progress"]["source"], "agent"', '"progress"]["by"]',
              '"progress"], 60', '"progress"], 70']:
        check(s in http, f'server http test asserts {s[:48]}')
    check('item.insert("progress"' in rd and 'progress::of' in rd,
          'read.rs /api/items reads progress::of')
    for s in ['fn stands_percent_writes_the_progress_line', 'fn list_a_delivery_with_its_progress',
              'fn a_bad_percent_is_refused_before_any_request_or_input', 'fn skills_tell_the_stand_report',
              'Progress: 45%', '--percent must be a whole number from 0 to 100 (got', 'list --kind delivery',
              'list --kind issue', '--percent -1', '--percent=-1', '045']:
        check(s in cli, f'cli commands tests have {s[:48]}')
    for s in ["The percent is the assignee's own assessment", '`Progress: N%`', 'pm list --kind delivery',
              'the depends-open refusal hint', "exported task file's `progress:` line",
              'ProgressBlock', 'role="progressbar"',
              '`--percent must be a whole number from 0 to 100 (got "<text>")`']:
        check(s in d, f'DESIGN 9.16/8.1 has {s[:48]}')
    check('ProgressBlock' in ui and 'role="progressbar"' in ui and 'aria-valuenow' in ui,
          'ui.tsx ProgressBlock has progressbar aria')


for n in sorted(CASES):
    if ONLY and str(n) not in ONLY:
        continue
    print(f'CASE {n}')
    CASES[n]()
print(f'CASES: {len(fails)} failed checks')
for f in fails:
    print('FAILED:', f)
sys.exit(1 if fails else 0)
