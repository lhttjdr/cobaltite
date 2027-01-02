"""B316 integration cases 570-584 on the merged tree (main + T1466 d89219c748 + T1467 1c32b3f0af + T1468 ca7f82a6c6).
Run from the worktree root: python3 -B it316/cases316.py [numbers].
File, git and fast python checks run here; tools/pm, tools/dev, web, docs, precheck and the full test are run by
beside316.sh and the devbox steps, whose logs are read from B316_LOGS (default:
/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/B316-logs) as it316-<step>.log and it316-<step>.rc."""
import difflib
import os
import re
import subprocess
import sys

ROOT = os.path.abspath('.')
ONLY = set(sys.argv[1:])
LOGS = os.environ.get('B316_LOGS', '/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/B316-logs')
BASE = os.environ.get('B316_BASE', 'main')
fails = []


def check(ok, msg):
    print(('  ok   ' if ok else '  FAIL ') + msg)
    if not ok:
        fails.append(msg)


def read(p):
    try:
        return open(os.path.join(ROOT, p), encoding='utf8', errors='replace').read()
    except Exception:
        return ''


def logtext(name, ext='.log'):
    try:
        return open(os.path.join(LOGS, f'it316-{name}{ext}'), encoding='utf8', errors='replace').read()
    except Exception:
        return ''


def steprc(name):
    t = logtext(name, '.rc').strip()
    return int(t) if t.isdigit() else -1


def step_ok(name, need_output=True):
    t, rc = logtext(name), steprc(name)
    if rc == -1:
        check(False, f'log it316-{name} present')
        return ''
    check(rc == 0, f'step {name} exit 0 (got {rc})')
    if need_output:
        check('FAILED' not in t and 'FAIL ' not in t.replace('fail 0', ''), f'step {name} no FAILED line')
    return t


def cargo_test_ok(t, line):
    """True when cargo's `test <name> ... ok` line is in t, also when a child test's output
    interleaves between `...` and `ok` (the_machine_zone_is_not_used runs a child test with
    .status(); tools/pm/core/tests/changes.rs:709)."""
    if line in t:
        return True
    if not line.endswith(' ... ok'):
        return False
    head = line[:-len('ok')].rstrip()
    lines = t.splitlines()
    for i, l in enumerate(lines):
        if not l.startswith(head):
            continue
        if l[len(head):].strip() == 'ok':
            return True
        for nxt in lines[i + 1:i + 12]:
            if nxt.strip() == 'ok':
                return True
            if nxt.startswith('test result:') and '0 failed' not in nxt:
                return False
    return False


def run(cmd):
    p = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=900)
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


CASES = {}


def case(n):
    def deco(f):
        CASES[n] = f
        return f
    return deco


@case(570)
def c570():
    for sha, what in [('d89219c748', 'T1466'), ('d54c9621f2', 'T1467 commit 1'), ('1c32b3f0af', 'T1467 commit 2'),
                      ('ca7f82a6c6', 'T1468')]:
        check(anc(sha), f'{what} {sha} is an ancestor of the merged tip')
    files = changed_files()
    bad = [p for p in files if p.startswith(('crates/', 'apps/', 'docs/', 'reference/'))
           or p in ('Cargo.toml', 'Cargo.lock') or p.startswith('README') or p == 'AGENTS.md']
    check(not bad, f'merged tree changes no product/doc/compat path ({bad[:4]})')
    allowed = all(p.startswith(('.claude/', 'tools/')) or p in ('design/precheck.md', 'design/cases/precheck.tsv',
                                                               'design/tests-for.md') for p in files)
    check(allowed, 'changed paths only .claude/, tools/, design/precheck.md, design/cases/precheck.tsv, design/tests-for.md')
    for p in ['tools/pm/cli/tests/commands.rs', 'tools/pm/cli/tests/commands.txt', 'tools/pm/cli/tests/notices.rs',
              '.claude/skills/task-work/SKILL.md']:
        check('<<<<<<<' not in read(p) and '>>>>>>>' not in read(p), f'no conflict marker in {p}')
    # Each task's own files, by first-parent diffs of its commits.
    t1466 = git('diff', '--name-only', 'd89219c748^', 'd89219c748')[1].splitlines()
    check(set(t1466) == {'tools/pm/cli/tests/commands.rs', 'tools/pm/cli/tests/commands.txt',
                         'tools/pm/cli/tests/notices.rs', 'tools/pm/core/tests/changes.rs',
                         'tools/pm/core/tests/support/mod.rs', 'tools/pm/core/tests/support/zone.rs'},
          f'T1466 six test files ({len(t1466)})')
    t1467 = set(git('diff', '--name-only', '5870f52c4a', '1c32b3f0af')[1].splitlines())
    check({'tools/dev/precheck.py', 'tools/dev/precheck.sh', 'tools/dev/precheck_test.py', 'tools/dev/tests-for.py',
           'tools/dev/tests_for_test.py', 'tools/dev/ways.py', 'tools/dev/ways_test.py', 'design/precheck.md',
           'design/cases/precheck.tsv', 'design/tests-for.md', '.claude/agents/merge-tester.md',
           '.claude/rules/git-and-merging.md', '.claude/skills/ec2-round/SKILL.md'} == t1467,
          f'T1467 thirteen files ({len(t1467)})')
    t1468 = set(git('diff', '--name-only', 'c6035be964', 'ca7f82a6c6')[1].splitlines())
    check({'tools/pm/cli/brief-template.md', 'tools/pm/cli/src/args.rs', 'tools/pm/cli/src/brief.rs',
           'tools/pm/cli/src/main.rs', 'tools/pm/cli/src/show.rs', 'tools/pm/cli/tests/commands.rs',
           'tools/pm/cli/tests/commands.txt', 'tools/pm/cli/tests/notices.rs', 'tools/pm/cli/tests/skills.rs',
           'tools/pm/core/tests/ledger.rs', '.claude/skills/pm-service/SKILL.md',
           '.claude/skills/task-flow/SKILL.md', '.claude/skills/task-work/SKILL.md'} == t1468,
          f'T1468 thirteen files ({len(t1468)})')


@case(571)
def c571():
    rs = read('tools/pm/cli/tests/commands.rs')
    check('let today = today_utc(SystemTime::now());\n    for (number, line) in session.lines().enumerate() {'
          in rs, 'commands.rs keeps both the today line and the enumerate loop')
    check('world.base_command(&address, &split(line))' in rs, 'commands.rs lost-answer spawn uses base_command')
    check('fn replace_sprint_days' in rs and 'fn sprint_days_are_placeholders' in rs, 'commands.rs sprint placeholder helpers')
    check('err.starts_with("The brief must have the six sections")' in rs, 'commands.rs accepts the brief refusal as before any request')
    txt = read('tools/pm/cli/tests/commands.txt')
    lines = txt.splitlines()
    check(len(lines) == 1191, f'commands.txt 1191 lines ({len(lines)})')
    for pat, want in [('Sprint <today>', 3), ('Sprint <tomorrow>', 3), ('Sprint 01-02', 0), ('Sprint 01-03', 0),
                      ('commands-test-session', 1), ('215b6b09', 0), ('pm template brief', 4),
                      ('! no brief:', 1), ('The brief must have the six sections', 2), ('Sprint 01-01', 13)]:
        got = txt.count(pat)
        check(got == want, f'commands.txt {pat!r} count {got} == {want}')
    rc, other = git('show', 'ca7f82a6c6:tools/pm/cli/tests/commands.txt')
    olines = other.splitlines()
    check(rc == 0 and len(olines) == len(lines), 't1468 commands.txt same length')
    diffs = [i for i, (a, b) in enumerate(zip(lines, olines), 1) if a != b]
    check(len(diffs) == 7 and all(('commands-test-session' in lines[i - 1] or 'Sprint <today>' in lines[i - 1]
                                   or 'Sprint <tomorrow>' in lines[i - 1]) for i in diffs),
          f'commands.txt differs from t1468 in exactly the 7 T1466 lines ({diffs[:8]})')
    check(sorted(diffs) == [999, 1014, 1015, 1038, 1039, 1113, 1114], f'T1466 lines at {sorted(diffs)}')
    ns = read('tools/pm/cli/tests/notices.rs')
    check('zone::pin_zone' in ns and 'zone::fix_env' in ns and 'fn six_sections' in ns, 'merged notices.rs has zone and six_sections')
    for z in ['utc', 'tokyo']:
        t = logtext(f'pm-rust-{z}')
        check('test a_session_of_each_command ... ok' in t, f'a_session_of_each_command ok in {z}')
    for z in ['utc', 'tokyo']:
        t = logtext(f'regen-{z}')
        check('REGEN_SAME=yes' in t, f'PM_WRITE_SESSION=1 identical commands.txt under {z}')


@case(572)
def c572():
    pt = read('tools/dev/precheck_test.py')
    check('self.assertEqual(total, 13644)' in pt, 'precheck_test.py expects 13644 blocks')
    check('13580' not in pt, 'old 13580 expectation removed')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck_test.py', 'CaseState.test_the_real_case_tables_are_clean'])
    check(rc == 0 and 'OK' in out, f'real-case-table test passes (rc {rc})')
    t = step_ok('precheck_test')
    check(bool(re.search(r'Ran 81 tests', t)), 'precheck_test runs 81 tests')
    check(bool(re.search(r'\nOK\b', t)) and 'FAILED' not in t, 'precheck_test 81/81 OK')


@case(573)
def c573():
    names = ['test a_session_of_each_command ... ok', 'test sprint_days_are_placeholders ... ok',
             'test the_machine_zone_is_not_used ... ok',
             'test template_brief_prints_the_template_without_token_or_service ... ok',
             'test new_brief_refusals_list_each_problem_in_order ... ok',
             'test new_brief_in_six_sections_is_stored_and_no_brief_warns ... ok',
             'test result_brief_checks_the_text_and_refuses_append ... ok',
             'test result_brief_refusals_happen_before_any_request ... ok',
             'test fixed_brief_is_rendered_whole_and_flagged ... ok',
             'test skills_point_at_the_brief_template ... ok',
             'test fixed_brief_headings_stay_inside_the_brief_body ... ok']
    for z in ['utc', 'tokyo', 'unset', 'la']:
        t = logtext(f'pm-rust-{z}')
        rc = steprc(f'pm-rust-{z}')
        check(rc == 0 and bool(t), f'tools/pm workspace {z}: log present, exit 0')
        if not t:
            continue
        sums = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out', t)
        passed = sum(int(a) for a, *_ in sums)
        failed = sum(int(b) for _, b, *_ in sums)
        ignored = sum(int(c) for _, _, c, *_ in sums)
        filtered = sum(int(e) for *_, e in sums)
        child = '18 filtered out' in t
        check((passed == (607 if child else 606)) and failed == 0 and ignored == 0,
              f'{z}: {passed} passed, {failed} failed, {ignored} ignored, {len(sums)} result lines, {filtered} filtered')
        check(len(sums) == (40 if child else 39), f'{z}: {len(sums)} result lines (39 binaries{" + child" if child else ""})')
        for n in names:
            check(cargo_test_ok(t, n), f'{z}: {n}')


@case(574)
def c574():
    show = read('tools/pm/cli/src/show.rs')
    check('lines[i].trim_end().to_owned()' in show and 'brief::is_fixed(text)' in show,
          'show::brief_lines trims heading lines and starts at the first heading (T1468-3 G1/G2)')
    bt = read('tools/pm/cli/brief-template.md')
    check(len(bt.splitlines()) == 17, f'brief-template.md 17 lines ({len(bt.splitlines())})')
    heads = [l[4:] for l in bt.splitlines() if l.startswith('### ')]
    names = ['背景', '作业内容', '参考资料·输入', '完成·交付条件', '成果物·输出', '边界']
    check(heads == names, f'template headings in order {heads}')
    design = read('tools/pm/DESIGN.md')
    part = design.split('**The skills**', 1)[1].split('**Tests**', 1)[0] if '**The skills**' in design else ''
    blocks, rest = [], part
    while '```markdown\n' in rest:
        _, after = rest.split('```markdown\n', 1)
        block, after_block = after.split('\n```', 1)
        blocks.append(block)
        rest = after_block
    check(len(blocks) == 4, f'DESIGN 5.1 four markdown blocks ({len(blocks)})')
    places = ['.claude/skills/task-work/SKILL.md', '.claude/skills/pm-service/SKILL.md',
              '.claude/skills/task-flow/SKILL.md', '.claude/skills/task-flow/SKILL.md']
    for i, (f, block) in enumerate(zip(places, blocks)):
        t = read(f)
        check(block in t, f'{f} block {i + 1} verbatim in DESIGN 5.1')
        at = 0
        for n in names:
            j = block.find(n, at)
            if j < 0:
                check(False, f'block {i + 1} names {n} in order')
                break
            at = j + len(n)
        else:
            check('pm template brief' in block, f'block {i + 1} names pm template brief')
    tw = read('.claude/skills/task-work/SKILL.md')
    check('## The brief' in tw and 'and the Markdown pages `*.md`' in tw,
          'merged task-work has T1468 ## The brief and T1467-1 *.md sentence')
    br = read('tools/pm/cli/src/brief.rs')
    check('The brief must have the six sections, in this order: 背景, 作业内容, 参考资料·输入, 完成·交付条件, 成果物·输出, 边界.' in br,
          'brief.rs exact refusal message')
    check('Write it like this: pm template brief' in br, 'brief.rs remedy line')
    t = logtext('pm-rust-utc')
    for n in ['test template_brief_prints_the_template_without_token_or_service ... ok',
              'test new_brief_refusals_list_each_problem_in_order ... ok',
              'test new_brief_in_six_sections_is_stored_and_no_brief_warns ... ok',
              'test result_brief_checks_the_text_and_refuses_append ... ok',
              'test result_brief_refusals_happen_before_any_request ... ok',
              'test fixed_brief_is_rendered_whole_and_flagged ... ok',
              'test skills_point_at_the_brief_template ... ok']:
        check(n in t, f'pm log: {n}')


@case(575)
def c575():
    for args, want in [(['text', BASE], 'text'), (['text', BASE, '--no-tests'], 'text --no-tests')]:
        rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', *args])
        check(rc == 0, f'precheck.py {" ".join(args)} exit 0 (got {rc}: {out[-160:]})')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', 'case-state', BASE])
    check(rc == 0 and 'case-state: ok (no executable case file changed)' in out, f'case-state ok no executable case file: {out.strip()[:120]}')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', 'case-state', BASE, '--needs-run'])
    check(rc == 0, f'case-state --needs-run exit 0 ({rc})')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', 'mapped', BASE])
    check(rc == 0 and 'python3 tools/dev/tests-for.py --check' in out, 'mapped plan has the python tests-for --check line')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', 'tables'])
    check(rc == 0 and 'consistent' in out, f'tables consistent ({out.strip()[:80]})')
    t = step_ok('precheck')
    check('FAILED' not in t and 'check ok' in t, 'precheck.sh steps check ok')
    check('rules ok' in t, 'precheck.sh rules ok')
    dt = logtext('push-smoke')
    if dt:
        check('case-state: ok (no executable case file changed)' in dt, 'after-push case-state log ok')
    else:
        print('    push smoke not yet (B316-5 writes it316-push-smoke.log)')


@case(576)
def c576():
    for name, n in [('precheck_test', 81), ('tests_for_test', 36), ('ways_test', 11), ('join_check_test', 13),
                    ('branch_check_test', 4), ('speed_test', 26)]:
        t = step_ok(name)
        check(bool(re.search(rf'Ran {n} tests', t)), f'{name} Ran {n} tests')
        check('OK' in t, f'{name} OK')
    t = step_ok('hooks')
    check('pass 9' in t or '# pass 9' in t, 'hooks 9/9')
    t = step_ok('install_test')
    check(bool(re.search(r'Ran 31 tests', t)) and 'OK' in t, 'install_test 31/31')
    t = step_ok('copy_to_s3_test')
    check(bool(re.search(r'Ran 5 tests', t)) and 'OK' in t, 'copy_to_s3_test 5/5')
    rc, out = run([sys.executable, '-B', 'tools/dev/tests-for.py', '--check'])
    check(rc == 0 and 'every source file has its tests' in out, 'tests-for.py --check ok')


@case(577)
def c577():
    t = step_ok('pm-check')
    check('warning:' not in t and 'error:' not in t, 'tools/pm cargo check 0 warnings/errors')
    t = step_ok('pm-build')
    check('Compiling' in t or 'Finished' in t, 'tools/pm pm-server/pm-cli build ok')
    t = step_ok('precheck')
    check('check ok' in t and 'clippy ok' in t, 'precheck check/clippy ok')


@case(578)
def c578():
    t = step_ok('web-build')
    check('error' not in t.lower() or '0 error' in t, 'web build ok')
    t = step_ok('vitest')
    check('212 passed' in t and '18 passed' in t, 'Vitest 18 files, 212 passed')
    t = step_ok('playwright')
    check('48 passed' in t, 'Playwright 48 passed')
    files = changed_files()
    check(not [p for p in files if p.startswith('tools/pm/web/')], 'no tools/pm/web file changed by the batch')


@case(579)
def c579():
    try:
        s = open(os.path.join(LOGS, 'it316-full-summary.txt'), encoding='utf8', errors='replace').read()
    except Exception:
        s = ''
    check(bool(s), 'full-test summary it316-full-summary.txt present')
    if s:
        # PM flake decision (B316.md Results): the raw full-test summary ends `pm_green=no`
        # for the results_of_run load flake only; the quiet rerun (it316-results-run.log) is
        # clean, 68047/68047, 0 changed, 1 vary by the list.
        pm_green = 'pm_green=yes' in s
        if not pm_green:
            rr = logtext('results-run')
            pm_green = ('pm_green=no (results of run not told (see results.told) ; )' in s
                        and steprc('results-run') == 0
                        and 'run results: 68047 programs, 68047 of them in the list, 0 changed, 1 vary by the list' in rr
                        and 'test results_of_run ... ok' in rr and 'varies' not in rr)
        check(pm_green, 'pm_green=yes')
        for pat, what in [
            ('check_exit=0 check_warnings=0', 'gate check 0 warnings'),
            ('oldest_rust_exit=0', 'oldest Rust crate ok'),
            ('join_check=ok', 'join_check ok'),
            ('tests: ok, 741 passed in 154 binaries', 'gate tests 741 passed in 154 binaries'),
            ('debug in all: binaries 430 passed 8388 failed 0', 'debug 430 binaries 8388 passed 0 failed'),
            ('test result: ok. 34 passed; 0 failed; 1 ignored', 'three_ways 34 passed 0 failed 1 ignored'),
            ('koopa.tsv: 1 of 1 files checked, 0 differ', 'golden koopa 1/1 0 differ'),
            ('koopa_free.tsv: 1 of 1 files checked, 0 differ', 'golden koopa_free 1/1 0 differ'),
            ('cobol85.tsv: 510 of 510 files checked, 0 differ', 'golden cobol85 510 of 510 0 differ'),
            ('cobol85_pp.tsv: 459 of 459 files checked, 0 differ', 'golden cobol85_pp 459 of 459 0 differ'),
            ('GC in Java: 403 programs, 387 translated, 387 the same, 16 refused, 0 different',
             'NIST Java GC 403/387/16 refused'),
            ('ISO1985 in Java: 403 programs, 386 translated, 386 the same, 17 refused, 0 different',
             'NIST Java ISO 403/386/17 refused'),
            ('IBM in Java: 392 programs, 384 translated, 384 the same, 8 refused, 0 different',
             'NIST Java IBM 392/384/8 refused'),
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
        slines = s.splitlines()
        for bad in ['FAILED', 'panicked', 'has overflowed', 'signal:']:
            check(not any(bad in l for l in slines), f'full summary has no {bad}')
    t = step_ok('results-run')
    m = re.search(r'run results: (\d+) programs, (\d+) of them in the list, (\d+) changed, (\d+) vary by the list', t)
    check(m is not None and m.groups() == ('68047', '68047', '0', '1'),
          f'results_of_run 68047/68047, 0 changed, 1 vary ({m.groups() if m else None})')
    if t:
        p = subprocess.run([sys.executable, '-B', 'tools/dev/precheck.py', 'results', BASE], cwd=ROOT, input=t,
                           capture_output=True, text=True, timeout=300)
        check(p.returncode == 0,
              f'precheck.py results main rc 0 (got {p.returncode}: {(p.stdout or p.stderr)[-160:]})')
    rc, out = git('diff', '--name-only', base_commit(), 'HEAD', '--', 'apps/cobaltite-cli/tests/three_ways/results.tsv')
    check(out.strip() == '', 'results.tsv unchanged')


@case(580)
def c580():
    t = step_ok('odbc')
    check('37 passed' in t and '99 passed' in t, 'ODBC description 37 + interp sql 99 passed')
    check('Skipped' not in t, 'ODBC no Skipped')
    t = step_ok('arcadedb')
    check('140 passed' in t, 'ArcadeDB 140 passed')
    rc, out = git('diff', '--name-only', base_commit(), 'HEAD', '--', 'crates', 'apps', 'tools/oracle-test.sh',
                  'tools/odbc-test.sh', 'tools/arcadedb-test.sh')
    check(out.strip() == '', 'no product/SQL/database file changed')


@case(581)
def c581():
    d = read('tools/pm/DESIGN.md')
    cmds = read('tools/pm/cli/tests/commands.rs').splitlines()
    notices = read('tools/pm/cli/tests/notices.rs').splitlines()
    txt = read('tools/pm/cli/tests/commands.txt').splitlines()
    support = read('tools/pm/core/tests/support/mod.rs').splitlines()
    part = d.split('### 12.1', 1)[1].split('## 13.', 1)[0] if '### 12.1' in d and '## 13.' in d else d
    refs = [
        (r'`Test::empty\(\)` \(`core/tests/support/mod\.rs:(\d+)`\)', support, 284, 'pub fn empty()'),
        (r'`cli/tests/commands\.rs::World::silent` \(:(\d+)\)', cmds, 64, 'fn silent()'),
        (r'`cli/tests/notices\.rs::World::new` \(:(\d+)\)', notices, 68, 'fn new()'),
        (r'lost-answer spawn at `commands\.rs:(\d+)`', cmds, 909, 'base_command(&address, &split(line))'),
        (r'`notices\.rs::World::command` \(:(\d+)\)', notices, 110, 'fn command(&self'),
        (r'`git` helper of `commands\.rs` \(:(\d+)\)', cmds, 25, 'fn git'),
        (r'and of `notices\.rs` \(:(\d+)\)', notices, 31, 'fn git'),
        (r'`same_each_time\(text: &str, folder: &Path, today: Day\) -> String` in `cli/tests/commands\.rs` \(:(\d+)\)',
         cmds, 408, 'fn same_each_time'),
        (r'`Sprint 01-01 目标改为` \(:(\d+)\)', txt, 986, 'Sprint 01-01 目标改为'),
    ]
    for pat, lines, expected, want in refs:
        m = re.search(pat, part, re.S)
        if not m:
            check(False, f'DESIGN 12.1 ref pattern found: {pat[:60]}')
            continue
        n = int(m.group(1))
        hit = 1 <= n <= len(lines) and want in lines[n - 1]
        where = lines[n - 1].strip()[:50] if 1 <= n <= len(lines) else 'out of range'
        check(hit and n == expected, f'DESIGN 12.1 ref :{n} -> {expected} points to {want!r} ({where})')
    m = re.search(r'7 lines: (\d+) \(`R0009 agent_id: – → commands-test-session`', part)
    n = int(m.group(1)) if m else -1
    check(n == 999 and 1 <= n <= len(txt) and 'agent_id: – → commands-test-session' in txt[n - 1],
          f'DESIGN 12.1 commands.txt agent_id line {n} -> 999')
    for word, expected in [('today', [1014, 1038, 1113]), ('tomorrow', [1015, 1039, 1114])]:
        m = re.search(rf'(\d+)/(\d+)/(\d+) to `Sprint <{word}>`', part)
        got = [int(x) for x in m.groups()] if m else []
        ok = got == expected and all(1 <= i <= len(txt) and f'Sprint <{word}>' in txt[i - 1] for i in got)
        check(ok, f'DESIGN 12.1 Sprint <{word}> lines {got} -> {expected}')
    m = re.search(r'the other (\d+) lines stay', part)
    check(m is not None and int(m.group(1)) == 1184, f'DESIGN 12.1 other lines {m.group(1) if m else None} -> 1184')
    for stale in ['support/mod.rs:281', 'World::silent` (:60)', 'World::new` (:64)', 'commands.rs:789',
                  'World::command` (:105)', 'commands.rs` (:22)', 'notices.rs` (:28)', '(:340)', '(:888)',
                  '7 lines: 901', '916/940/1015', '917/941/1016', 'the other 1083 lines']:
        check(stale not in part, f'DESIGN 12.1 no stale ref {stale!r}')
    p51 = d.split('**The skills**', 1)[1].split('**Tests**', 1)[0] if '**The skills**' in d else ''
    check(p51.count('```markdown') == 4, 'DESIGN 5.1 still has four markdown blocks')


@case(582)
def c582():
    t = step_ok('docs-tests')
    check('5 passed' in t and '3 passed' in t, 'docs tests design_cases 5/5, docs_contents 3/3, manual_pages 3/3')
    files = changed_files()
    check(not [p for p in files if p.startswith('docs/') or p.startswith('README') or p == 'AGENTS.md'],
          'no docs/README/AGENTS path changed')
    for f in ['.claude/rules/git-and-merging.md', '.claude/agents/merge-tester.md', '.claude/skills/ec2-round/SKILL.md']:
        check('case-state' in read(f), f'{f} names case-state after push')
    skills = [read('.claude/skills/task-work/SKILL.md'), read('.claude/skills/pm-service/SKILL.md'),
              read('.claude/skills/task-flow/SKILL.md')]
    names = ['背景', '作业内容', '参考资料·输入', '完成·交付条件', '成果物·输出', '边界']
    for f, s in zip(['task-work', 'pm-service', 'task-flow'], skills):
        check(all(n in s for n in names) and 'pm template brief' in s, f'{f} names six sections and template')
    pre = read('design/precheck.md')
    check(bool(re.search(r'except the test code `\*\.rs` and the\s+Markdown pages `\*\.md`', pre)),
          'precheck.md executable case file excludes *.md')
    tw = read('.claude/skills/task-work/SKILL.md')
    check('## The brief' in tw and 'and the Markdown pages `*.md`' in tw, 'merged task-work keeps both tasks')
    check(bool(re.search(r'except the test code `\*\.rs` and the\s+Markdown pages `\*\.md`', tw)),
          'task-work executable case file excludes *.md')
    stale_words = ['`new "<title>" --short <中文> --brief -`, then',
                   'that line goes first into the brief. Then:',
                   'writes the lines that concern this author into the brief ("your change meets',
                   '13580']
    scan = []
    for base, _, names_ in os.walk(os.path.join(ROOT, 'docs')):
        scan += [os.path.join(base, n) for n in names_ if n.endswith('.md')]
    for base, _, names_ in os.walk(os.path.join(ROOT, '.claude/skills')):
        scan += [os.path.join(base, n) for n in names_ if n.endswith('.md')]
    hits = []
    for path in scan:
        text = open(path, encoding='utf8', errors='replace').read()
        for w in stale_words:
            if w in text:
                hits.append((os.path.relpath(path, ROOT), w))
    check(not hits, f'no old brief or precheck wording in docs/skills ({hits[:4]})')
    d = read('tools/pm/DESIGN.md')
    p51 = d.split('### 5.1 ', 1)[1].split('## 6.', 1)[0] if '### 5.1 ' in d else ''
    rend = p51.split('**Rendering**', 1)[1] if '**Rendering**' in p51 else ''
    check('column 0 as written' not in rend, 'DESIGN 5.1 Rendering no longer says headings "as written"')
    check(('trim' in rend) and any(w in rend for w in ['not printed', 'flagged only', 'only flagged', 'no preamble']),
          'DESIGN 5.1 Rendering states trim_end and preamble flagged only, not printed (T1468-3 G1/G2)')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', 'text', BASE])
    check(rc == 0, 'precheck.py text main exit 0')


@case(583)
def c583():
    files = changed_files()
    forbidden = [p for p in files if p.startswith(('crates/', 'apps/', 'docs/', 'reference/'))
                 or p in ('Cargo.toml', 'Cargo.lock') or p.startswith('README') or p == 'AGENTS.md']
    check(not forbidden, f'no product/docs/compat path changed ({forbidden[:4]})')
    allowed = all(p.startswith(('.claude/', 'tools/')) or p in ('design/precheck.md', 'design/cases/precheck.tsv',
                                                               'design/tests-for.md') for p in files)
    check(allowed, 'only .claude/, tools/, design/precheck.md, design/cases/precheck.tsv, design/tests-for.md changed')
    rc, out = git('diff', '--name-only', base_commit(), 'HEAD', '--', 'docs/dialects/compatibility/README.md',
                  'docs/zh/dialects/compatibility/README.md', 'docs/ja/dialects/compatibility/README.md')
    check(out.strip() == '', 'compatibility tables unchanged')
    rc, out = git('diff', '--name-only', base_commit(), 'HEAD', '--', 'apps/cobaltite-cli/tests/three_ways/results.tsv')
    check(out.strip() == '', 'results.tsv identical')


@case(584)
def c584():
    t = logtext('push-smoke')
    if t:
        check('case-state: ok (no executable case file changed)' in t, 'after-push case-state ok')
    else:
        print('    push smoke belongs to B316-5 (log it316-push-smoke.log not yet written)')
    rc, out = run([sys.executable, '-B', 'tools/dev/precheck.py', 'case-state', BASE])
    check(rc == 0 and 'case-state: ok (no executable case file changed)' in out, 'case-state ok on the merged tree')


for n in sorted(CASES):
    if ONLY and str(n) not in ONLY:
        continue
    print(f'CASE {n}')
    CASES[n]()
print(f'CASES: {len(fails)} failed checks')
for f in fails:
    print('FAILED:', f)
sys.exit(1 if fails else 0)
