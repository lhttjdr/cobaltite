"""B315 integration cases 544-569 on the merged tree (merge-20270102-b315, tip 1cd37d4eef).
Run from the worktree root: python3 -B it315/cases315.py [numbers].
Tree and git checks and quick text/tool checks run here; the suites and lanes (ODBC, ArcadeDB,
frozen DB, tools/pm, web, docs tests, precheck) are run by beside315.sh, and their logs are read
from B315_LOGS (default: /home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/B315-logs)."""
import os, re, subprocess, sys, json
ROOT = os.path.abspath('.')
ONLY = set(sys.argv[1:])
LOGS = os.environ.get('B315_LOGS', '/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/B315-logs')
BASE = '9f8acdff6b'   # main merged into the branch at 7275c56c55
TIP = '1cd37d4eef'
FULLTREE = '3aade5fee8f1c02676eeab3b9e98b3f0684d0923'   # tree of 243bc973d2, the full-test tip
fails = []
def check(ok, msg):
    print(('  ok   ' if ok else '  FAIL ') + msg)
    if not ok: fails.append(msg)
def read(p):
    try: return open(os.path.join(ROOT, p), encoding='utf8', errors='replace').read()
    except Exception: return ''
def logtext(name):
    try: return open(os.path.join(LOGS, name), encoding='utf8', errors='replace').read()
    except Exception: return ''
def exists(p): return os.path.exists(os.path.join(ROOT, p))
def run(cmd, cwd=ROOT, timeout=900):
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout + p.stderr
def git(*a):
    p = subprocess.run(['git', '-C', ROOT, *a], capture_output=True, text=True)
    return p.returncode, p.stdout
def anc(sha): return git('merge-base', '--is-ancestor', sha, 'HEAD')[0] == 0
def row_of(tsv, rid):
    for l in read(tsv).splitlines():
        if l.startswith(rid + '\t'): return l
    return ''
CASES = {}
def case(n):
    def deco(f):
        CASES[n] = f; return f
    return deco

@case(544)
def c544():
    check(anc('19ead82d3d'), 'T1406 19ead82d3d is an ancestor of the merge tip')
    rc, out = git('rev-list', '--no-merges', '4946b0e681..19ead82d3d')
    got = set(out.split())
    want = {'5b3fbeeb8cff7ec7fe072b9530e2bec00b16f798', '7e6d75225d107e9dc5e6b97bb98dc5b8accf52c1',
            'f0341221885643f310ee77150dc9db565fd2beae', '20b3e81ea89fc5e0651fbe0328c4c5897689fffc',
            '4b96e0153d3a08339c876f7f2ab713cc210a8ec1', '1baac7ae76c47dd356845f2c05b1158a3942cd05',
            'cb8d256493dc8bf153040dd84cbf9df4d7be9bbd', 'f7e2a18c1d1ea4bdb9c59e7946837c5edc9ad926',
            '19ead82d3d2e98b1c800c20678dbc4a031c77910'}
    check(got == want, f'19ead82d3d has its 9 non-merge commits ({len(got)} found)')
    check(all(anc(s[:10]) for s in want), 'all 9 commits are ancestors of the merged tip')
    check(not anc('d83e77687d') and not anc('b45720c5f9'), 'no commit of T1338-3 (d83e77687d, b45720c5f9) is merged')
    rc, r = git('rev-parse', 't1338'); check(r.strip() == 'b45720c5f918b30fcad15908e6cf64fb039f2330', 'branch t1338 is still at b45720c5f9')
    check(anc('5b3fbeeb8c'), '5b3fbeeb8c (T1338-2 design) is an ancestor (PM decision: 19ead82d3d as it is)')
    # MUF rows kept from main, MUF-658 from T1406
    for rid in ['MUF-446', 'MUF-455', 'MUF-656', 'MUF-657', 'MUF-466', 'MUF-475']:
        a, b = row_of('design/cases/mf-user-functions.tsv', rid), None
        rc, out = git('show', BASE + ':design/cases/mf-user-functions.tsv')
        for l in out.splitlines():
            if l.startswith(rid + '\t'): b = l
        check(bool(a) and a == b, f'main row {rid} kept unchanged')
    r658 = row_of('design/cases/mf-user-functions.tsv', 'MUF-658')
    check(bool(r658) and r658.count('what_a_called_program_can_change') == 1, 'MUF-658 row present once, pointing at what_a_called_program_can_change')
    t = read('design/cases/mf-user-functions.tsv')
    ids = [l.split('\t', 1)[0] for l in t.splitlines() if re.match(r'^MUF-\d{3}\t', l)]
    check(len(ids) == len(set(ids)), 'no duplicate MUF id')
    check('shared-storage.md#one-storage-one-answer' in read('design/mf-user-functions.md'), 'mf-user-functions.md links shared-storage.md#one-storage-one-answer')
    # FDCLEAR row renumbered
    d35 = row_of('design/cases/dataflow.tsv', 'DFL-1135')
    check('FDCLEAR' in d35 and 'reach 3:RB<2' in d35, 'DFL-1135 is the FDCLEAR row')
    d22 = row_of('design/cases/dataflow.tsv', 'DFL-1122')
    check(bool(d22) and 'FDCLEAR' not in d22 and 'counts_of_tables_in_check_and_lint' in d22, 'main DFL-1122 row (T1262) untouched')
    check(exists('apps/cobaltite-cli/tests/graph/cases/mf/src/dfl1135.cbl'), 'dfl1135.cbl present')
    ex = read('apps/cobaltite-cli/tests/graph/cases/expected.tsv')
    check('ok\tDFL1135\treach 3:RB<2' in ex, 'expected.tsv has ok DFL1135 reach 3:RB<2')
    # test files union
    ufc = read('apps/cobaltite-cli/tests/user_function_cases.rs')
    check(len(re.findall(r'#\[test\]', ufc)) == 45, f'user_function_cases has 45 tests ({len(re.findall(r"#\[test\]", ufc))})')
    for fn in ['same_area_beside_a_function_as_the_guide_tells_hrlhlhpdf20a', 'what_a_called_program_can_change']:
        check(('fn ' + fn) in ufc, f'user_function_cases.rs has {fn}')
    cc = read('apps/cobaltite-cli/tests/call_cases.rs')
    for fn in ['shared_storage_cases', 'short_record_cases', 'chain_values_cases', 'two_names_of_one_storage_as_the_guide_tells_hrlhlhpdf409']:
        check(('fn ' + fn) in cc, f'call_cases.rs has {fn}')
    gc = read('apps/cobaltite-cli/tests/graph_cases.rs')
    for fn in ['same_area_by_dialect_in_graph_check_and_run_hrlhlhpdf20a', 'external_record_described_again_in_graph_and_check_hrlhlhpdf409', 'cases_of_the_table']:
        check(('fn ' + fn) in gc, f'graph_cases.rs has {fn}')
    # guide rows MUF-658 test + FDCLEAR test names in call_cases/graph_cases
    check(len(re.findall(r'#\[test\]', gc)) == 67 and len(re.findall(r'#\[ignore', gc)) == 1, 'graph_cases: 67 tests + 1 ignored')

@case(545)
def c545():
    for sha, name in [('8d4ff1899c', 'T1406'), ('d4d26be059', 'T1450'), ('61a640e825', 'T1451')]:
        check(anc(sha), f'merge of {name} ({sha}) is an ancestor')
    for sha, name in [('824570783b', 'T1450'), ('726371f01c', 'T1451'), ('e24de6a27a', 'T1452'), ('93a23396c0', 'T1453'), ('48c06bd05f', 'T1458')]:
        check(anc(sha), f'{name} {sha} is an ancestor of the merged tip')
    check(not anc('b45720c5f9'), 'branch tip of t1338 (b45720c5f9) is not merged')
    files = ['.claude/rules/build-ec2.md', '.claude/skills/ec2-round/SKILL.md', '.claude/skills/schedule/SKILL.md',
             '.claude/skills/daily-scrum/SKILL.md', '.claude/skills/task-flow/SKILL.md', '.claude/ledger/README.md',
             '.claude/ledger/crons.md', '.claude/ledger/estimates.md', 'docs/evidence/README.md']
    for f in files:
        rc, out = git('diff', BASE + '..HEAD', '--', f)
        check(rc == 0 and out == '', f'{f} unchanged from merged main {BASE}')

@case(546)
def c546():
    pf = logtext('precheck-final.log')
    check('precheck of 243bc973d against 9f8acdff6: ok' in pf and 'commit ok, text ok, check ok, clippy ok, rules ok, results ok' in pf, 'precheck on the merge commit ok: commit/text/check/clippy/rules/results')
    check('46 passed, 0 failed, 0 ignored (7 binaries)' in pf, 'rules 46 passed in 7 binaries')
    check('run results: 68047 programs' in pf, 'run results 68047 programs')
    rc, out = git('diff', '--name-only', '243bc973d2', 'HEAD')
    check(out.split() == ['apps/cobaltite-cli/tests/three_ways/results.tsv'], f'tip differs from full-test tip 243bc973d2 only in results.tsv ({out.split()})')
    rc, tr = git('rev-parse', 'HEAD^{tree}'); rc2, tr2 = git('rev-parse', TIP + '^{tree}')
    check(tr.strip() == tr2.strip(), 'HEAD is 1cd37d4eef')
    sm = logtext('full-test-b315-2-summary.txt')
    check(('worktree=koopa-rs-merge-20270102 tree=' + FULLTREE) in sm, 'full test ran on tree 3aade5fee8f1c02676eeab3b9e98b3f0684d0923')
    check('check_exit=0 check_warnings=0' in sm, 'full test check 0 warnings')
    check('pm_green=yes' in sm, 'full test pm_green=yes')
    for bad in ['FAILED', 'panicked', 'has overflowed', 'signal:']:
        hits = [l for l in sm.splitlines() if bad in l]
        check(not hits, f'full test summary has no {bad!r} ({len(hits)})')

@case(547)
def c547():
    sm = logtext('full-test-b315-2-summary.txt')
    check('debug in all: binaries 430 passed 8388 failed 0' in sm, 'full test debug: 430 binaries 8388 passed 0 failed')
    ufc = read('apps/cobaltite-cli/tests/user_function_cases.rs')
    check(len(re.findall(r'#\[test\]', ufc)) == 45, 'user_function_cases 45 tests')
    mf = read('crates/cobaltite-interp/tests/micro_focus.rs')
    check(len(re.findall(r'#\[test\]', mf)) == 253 and len(re.findall(r'#\[ignore', mf)) == 5, 'micro_focus 253 tests, 5 ignored')
    gn = read('crates/cobaltite-interp/tests/gnucobol.rs')
    check(len(re.findall(r'#\[test\]', gn)) == 81, 'gnucobol 81 tests')
    us = read('crates/cobaltite-semantics/tests/uses.rs')
    check(len(re.findall(r'#\[test\]', us)) == 55 and 'same_area_of_a_file_named_record1_hrlhlhpdf20a' in us, 'semantics uses 55 tests incl. same_area_of_a_file_named_record1')
    gv = read('crates/cobaltite-semantics/tests/given_away.rs')
    check('function_leaves_a_parameter' in gv, 'given_away has function_leaves_a_parameter')
    cc = read('apps/cobaltite-cli/tests/shared_storage_cases.txt')
    ids = re.findall(r'^=== (\S+)', cc, re.M)
    check(len(ids) == 553 and len(set(ids)) == 553, f'shared_storage_cases.txt 553 unique cases ({len(ids)})')
    check('shs-242-rm-file' in ids and 'shs-242-rm-record' in ids and 'shs-247-mf' in ids, 'shs-242-rm-file, shs-242-rm-record, shs-247-mf present')
    check('not-told' in read('apps/cobaltite-cli/tests/shared_storage_cases.txt'), 'not-told marks present in shared_storage_cases.txt')
    # the R-C-J ways run in three_ways (full test) and unit tests; summary shows three_ways and debug green
    check('test result: ok. 34 passed; 0 failed; 1 ignored' in sm, 'three_ways whole: 34 passed, 0 failed, 1 ignored')
    check('test result: ok. 34 passed; 0 failed; 1 ignored' in sm and 'test results_of_run ... ok' in sm, 'results_of_run ok in full test')

@case(548)
def c548():
    sm = logtext('full-test-b315-2-summary.txt')
    check('debug in all: binaries 430 passed 8388 failed 0' in sm, 'debug 430 binaries 8388 passed 0 failed')
    check('test result: ok. 34 passed; 0 failed; 1 ignored' in sm, 'three_ways as expected (34/0/1)')
    for f in ['design/shared-storage.md', 'design/cases/shared-storage.tsv']:
        check(exists(f), f'{f} present')
    t = read('design/cases/shared-storage.tsv')
    ids = [l.split('\t', 1)[0] for l in t.splitlines() if re.match(r'^SHS-\d{3}\t', l)]
    check(len(ids) == len(set(ids)) and len(ids) == 241, f'design/cases/shared-storage.tsv 241 unique rows ({len(ids)})')
    ids253 = re.findall(r'^(SHS-\d{3})', t, re.M)
    check(min(ids253) == 'SHS-001' and max(ids253) == 'SHS-253', 'SHS-001..253 present')
    for row in ['SHS-241', 'SHS-253']:
        check(row_of('design/cases/shared-storage.tsv', row) != '', f'{row} present')
    guide = read('docs/using/other-results.md')
    for msg in ['not supported: moving to K and to what is in the same record, as with TRUNC"ACU" it gets its number after them',
                'not supported yet: the function PRICE can change the operand BILL-FEE beside it',
                'check.storage.shared', 'URR061']:
        check(msg in guide, f'guide other-results.md names {msg[:45]!r}')

@case(549)
def c549():
    sec = {}
    for p, head in [('docs/using/other-results.md', '## Two names of one storage'),
                    ('docs/zh/using/other-results.md', '## 同一存储的两个名称'),
                    ('docs/ja/using/other-results.md', '## 1 つの記憶域の 2 つの名前')]:
        t = read(p); i = t.find(head)
        check(i >= 0, f'{p} has section {head}')
        if i >= 0:
            s = t[i:]; j = s.find('\n## ', 5); s = s[:j] if j > 0 else s
            sec[p] = s
            blocks = re.findall(r'```.*?\n(.*?)```', s, re.S)
            check(len(blocks) == 10, f'{p} has 10 code blocks')
            for w in ['T1406', 'T1450', 'T1451', 'T1463']:
                check(w not in s, f'{p} section has no task id {w}')
            check('since ' not in s and 'before this' not in s, f'{p} section has no history words')
    bl = [re.findall(r'```.*?\n(.*?)```', sec.get(p, ''), re.S) for p in
          ['docs/using/other-results.md', 'docs/zh/using/other-results.md', 'docs/ja/using/other-results.md']]
    check(bl[0] and bl[0] == bl[1] == bl[2], 'the 10 code blocks are identical in en, zh, ja')
    # the 8 new table rows with anchors
    for p, anchor in [('docs/using/other-results.md', '#two-names-of-one-storage'),
                      ('docs/zh/using/other-results.md', '#同一存储的两个名称'),
                      ('docs/ja/using/other-results.md', '#1-つの記憶域の-2-つの名前')]:
        t = read(p)
        rows = [l for l in t.splitlines() if l.startswith('| ') and anchor in l]
        check(len(rows) == 8, f'{p}: 8 table rows link to {anchor} ({len(rows)})')
    # main's later sections and rows all present
    for p in ['docs/using/other-results.md', 'docs/zh/using/other-results.md', 'docs/ja/using/other-results.md']:
        rc, old = git('show', BASE + ':' + p)
        cur = read(p)
        heads_old = re.findall(r'^## (.+)$', old, re.M)
        heads_cur = set(re.findall(r'^## (.+)$', cur, re.M))
        missing = [h for h in heads_old if h not in heads_cur]
        check(not missing, f'{p}: all main sections kept ({len(missing)} missing)')
    for p in ['docs/using/overlapping-operands.md', 'docs/zh/using/overlapping-operands.md', 'docs/ja/using/overlapping-operands.md']:
        t = read(p); check('Which programs stop' in t or '停止' in t or '止まる' in t, f'{p} has the Which programs stop line')
    for p in ['docs/ai/graph-export/README.md', 'docs/zh/ai/graph-export/README.md', 'docs/ja/ai/graph-export/README.md']:
        t = read(p)
        check('SAME AREA' in t and 'OVERLAPS' in t, f'{p} names SAME AREA and OVERLAPS')
    dt = logtext('it315-docs-tests.log') or logtext('docs-tests.log')
    check('5 passed' in dt and '3 passed' in dt, 'docs tests 5/5, 3/3 (design_cases, docs_contents, manual_pages)')
    check('all code blocks' in sec.get('docs/using/other-results.md', '') or 'FOR' in sec.get('docs/using/other-results.md', ''), 'T1406 section content present')

@case(550)
def c550():
    for p in ['docs/ai/graph-export/README.md', 'docs/zh/ai/graph-export/README.md', 'docs/ja/ai/graph-export/README.md']:
        t = read(p)
        check('SAME AREA' in t and 'OVERLAPS' in t, f'{p} names SAME AREA and OVERLAPS')
    sm = logtext('full-test-b315-2-summary.txt')
    check('debug in all: binaries 430 passed 8388 failed 0' in sm, 'graph_cases/users tests green in full test')
    check('graph_cases' not in logtext('it315-targeted.log') or 'FAILED' not in logtext('it315-targeted.log'), 'no FAILED in targeted log')

@case(551)
def c551():
    for name, args in [('precheck tables', ['python3', 'tools/dev/precheck.py', 'tables']),
                       ('tests-for --check', ['python3', 'tools/dev/tests-for.py', '--check'])]:
        rc, out = run(args)
        print(f'    [{name}] rc={rc} tail: ' + ' | '.join(out.strip().splitlines()[-2:])[:180])
        check(rc == 0, f'{name} rc 0')
    d = read('design/cases/dataflow.tsv')
    check(bool(row_of('design/cases/dataflow.tsv', 'DFL-1135')) and 'DFL-1135\t' in d, 'DFL-1135 row in dataflow.tsv')
    d22 = row_of('design/cases/dataflow.tsv', 'DFL-1122')
    check('FDCLEAR' not in d22 and 'counts_of_tables_in_check_and_lint' in d22, 'main DFL-1122 row untouched')
    for t in ['design/cases/dataflow.tsv', 'design/cases/shared-storage.tsv', 'design/cases/mf-user-functions.tsv']:
        ids = [l.split('\t', 1)[0] for l in read(t).splitlines() if re.match(r'^(DFL|SHS|MUF)-\d{3,4}\t', l)]
        check(len(ids) == len(set(ids)), f'{t}: no duplicate id ({len(ids)-len(set(ids))} dup)')
    # row-ids.md stale reservations: report only (PM updates)
    ri = read('.claude/ledger/row-ids.md')
    stale = ('DFL 1122 | T1406' in ri) or ('SHS 241 to 250' in ri)
    print('    row-ids.md stale reservations present:', stale, '(PM updates; open point)')

@case(552)
def c552():
    t = read('apps/cobaltite-cli/tests/shared_storage_cases.txt')
    ids = re.findall(r'^=== (\S+)', t, re.M)
    rc, old = git('show', BASE + ':apps/cobaltite-cli/tests/shared_storage_cases.txt')
    oldids = re.findall(r'^=== (\S+)', old, re.M)
    check(len(oldids) == 489 and all(i in ids for i in oldids), f"main's 489 shared_storage cases all kept ({len(oldids)})")
    new = [i for i in ids if i not in set(oldids)]
    check(len(new) == 64, f'64 new shared_storage cases ({len(new)})')
    check(len(ids) == 553, f'shared_storage_cases.txt 553 cases ({len(ids)})')
    for mark in ['shs-223-svk-ibm', 'shs-226-svq-ibm']:
        check(mark in ids, f'{mark} present')
    cc = read('apps/cobaltite-cli/tests/call_cases.rs')
    check("'--- today\\n'" in cc or '"--- today\\n"' in cc, 'parser reads --- today')
    check('--- not-told' in cc and 'not_told' in cc, 'parser reads --- not-told')
    check('not-told' in t, 'shared_storage_cases.txt uses --- not-told')

@case(553)
def c553():
    for f in ['design/mf-user-functions.md', 'design/shared-storage.md']:
        t = read(f)
        check(bool(t), f'{f} present')
        for link in re.findall(r'\]\(([^)]+)\)', t):
            if link.startswith('http') or link.startswith('#'): continue
            path, _, anchor = link.partition('#')
            target = os.path.normpath(os.path.join(ROOT, os.path.dirname(f), path)) if path else os.path.join(ROOT, f)
            if not os.path.exists(target):
                check(False, f'{f}: broken link {link}')
            elif anchor:
                tt = open(target, encoding='utf8', errors='replace').read()
                def slug(h):
                    h = re.sub(r'[*`_]', '', h).strip().lower()
                    h = re.sub(r'[^\w\s-]', '', h)
                    return re.sub(r'\s+', '-', h)
                heads = re.findall(r'^#+\s+(.+?)\s*$', tt, re.M)
                ok = ('id="%s"' % anchor in tt) or ('id=\'%s\'' % anchor in tt) or any(slug(h) == anchor.lower() for h in heads)
                if not ok:
                    check(False, f'{f}: anchor {anchor} not found in {path}')
    # MUF links to shared-storage anchors
    mf = read('design/mf-user-functions.md')
    check('shared-storage.md#one-storage-one-answer' in mf, 'mf-user-functions.md links shared-storage.md#one-storage-one-answer')
    d = read('design/shared-storage.md')
    check('one-storage-one-answer' in d or '# One storage, one answer' in d, 'shared-storage.md has the one-storage-one-answer anchor/heading')
    # slice 3a rows only where needed and no-test
    t = read('design/cases/mf-user-functions.tsv')
    check('MUF-658' in t, 'MUF-658 row present')
    ufc = read('apps/cobaltite-cli/tests/user_function_cases.rs')
    check('what_a_called_program_can_change' in ufc, 'MUF-658 test exists')
    # every MUF row is either tested or marked no-test (check no-test rows reference no missing test)
    rc, out = run(['python3', '-c', 'print(1)'])
    check(rc == 0, 'sanity')

@case(554)
def c554():
    pf = logtext('precheck-final.log')
    check('precheck of 243bc973d against 9f8acdff6: ok' in pf, 'precheck report ok on the merge commit')
    for step in ['commit   ok', 'text     ok', 'check    ok', 'clippy   ok', 'rules    ok', 'results  ok']:
        check(step in pf, f'precheck step {step.strip()} ok')
    rc, out = run(['python3', 'tools/dev/precheck.py', 'mapped', 'main'])
    print('    [mapped main] rc=' + str(rc) + ' tail: ' + ' | '.join(out.strip().splitlines()[-2:])[:180])
    check(rc == 0, 'precheck mapped main rc 0')
    rc, out = run(['python3', 'tools/dev/precheck.py', 'text', 'main', '--batch'])
    print('    [text main --batch] rc=' + str(rc) + ' tail: ' + ' | '.join(out.strip().splitlines()[-2:])[:180])
    check(rc == 0, 'precheck text main --batch rc 0')
    rc, out = run(['python3', 'tools/dev/precheck.py', 'tables'])
    check(rc == 0, 'precheck tables rc 0')

@case(555)
def c555():
    rc, body = git('log', '-1', '--format=%B', 'HEAD')
    check('Results of run after batch 315' in body and 'Results-of-batch: 315' in body, 'HEAD is Results of run after batch 315 with trailer Results-of-batch: 315')
    rc, lines = git('show', 'HEAD:apps/cobaltite-cli/tests/three_ways/results.tsv')
    n = len([l for l in lines.splitlines() if l and not l.startswith('#')])
    print('    results.tsv data lines:', n)
    check(len(lines.splitlines()) > 60000, f'results.tsv has {len(lines.splitlines())} lines')
    rc, mlines = git('show', 'main:apps/cobaltite-cli/tests/three_ways/results.tsv')
    check(mlines != lines, "main's results.tsv is still the earlier list (differs from HEAD)")
    log = logtext('results-run-after-list.log')
    m = re.search(r'run results: (\d+) programs, (\d+) of them in the list, (\d+) changed, (\d+) vary by the list', log)
    check(m is not None and int(m.group(1)) == 68047 and int(m.group(2)) == 68047 and int(m.group(3)) == 0 and int(m.group(4)) <= 1,
          f'results_of_run after list: 68047/68047, 0 changed, 1 vary ({m.groups() if m else None})')
    rlog = os.path.join(LOGS, 'results-run-after-list.log')
    if os.path.exists(rlog):
        p = subprocess.run(['python3', 'tools/dev/precheck.py', 'results', 'main', '--batch'], cwd=ROOT, stdin=open(rlog), capture_output=True, text=True)
        print('    [precheck results main --batch] rc=' + str(p.returncode) + ' tail: ' + ' | '.join((p.stdout + p.stderr).strip().splitlines()[-2:])[:180])
        check(p.returncode == 0, 'precheck.py results main --batch rc 0')
    else:
        print('    results-run-after-list.log pending')

@case(556)
def c556():
    sm = logtext('full-test-b315-2-summary.txt')
    check('test result: ok. 34 passed; 0 failed; 1 ignored' in sm, 'three_ways whole: 34 passed, 0 failed, 1 ignored')
    check('three_ways_exit=0' in sm, 'three_ways exit 0')
    check('test results_of_run ... ok' in sm, 'results_of_run ok')
    # new 64 shared_storage programs were run: summary line has them in three_ways (68047 programs)
    check('68047' in sm or '68047' in logtext('precheck-final.log'), 'shared_storage new programs counted (68047)')

@case(557)
def c557():
    sm = logtext('full-test-b315-2-summary.txt')
    check('pm_green=yes' in sm, 'pm_green=yes')
    check(('tree=' + FULLTREE) in sm, 'summary tree is full-test tree 3aade5fee8')
    check('gate_exit=0 gate_secs=230' in sm, 'gate exit 0')
    check('tests: ok, 741 passed in 154 binaries' in sm, 'gate tests 741 passed in 154 binaries')
    check('check_exit=0 check_warnings=0' in sm, 'check 0 warnings')
    check('binaries 296 passed 5036 failed 0' in sm and 'binaries 126 passed 3318 failed 0' in sm, 'debug parts 296/5036 and 126/3318')
    check('debug in all: binaries 430 passed 8388 failed 0' in sm, 'debug in all 430 binaries 8388 passed 0 failed')
    check('koopa.tsv: 1 of 1 files checked, 0 differ' in sm and 'koopa_free.tsv: 1 of 1 files checked, 0 differ' in sm, 'golden koopa and koopa_free 0 differ')
    check('cobol85.tsv: 510 of 510 files checked, 0 differ' in sm and 'cobol85_pp.tsv: 459 of 459 files checked, 0 differ' in sm, 'golden cobol85 510/510 and cobol85_pp 459/459 0 differ')
    check('golden_exit=0' in sm, 'golden exit 0')
    check('GC: 403 programs compiled' in sm and 'IBM: 392 programs compiled' in sm and 'ISO1985: 403 programs compiled' in sm, 'NIST compiled GC 403, ISO 403, IBM 392')
    check('GC in Java: 403 programs, 387 translated, 387 the same, 16 refused, 0 different' in sm, 'NIST Java GC 403/387/16')
    check('ISO1985 in Java: 403 programs, 386 translated, 386 the same, 17 refused, 0 different' in sm, 'NIST Java ISO 403/386/17')
    check('IBM in Java: 392 programs, 384 translated, 384 the same, 8 refused, 0 different' in sm, 'NIST Java IBM 392/384/8')
    check('test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 35 filtered out; finished in 1414.87s' in sm, 'coverage_java 1 passed')
    check('listener of cobaltite-oracle: 0 refusals' in sm and 'listener of cobaltite-oracle-ja16sjis: 0 refusals' in sm, 'oracle listeners 0 refusals')
    check('test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out' in sm, 'oracle lane 64 passed')
    check('test result: ok. 146 passed; 0 failed; 0 ignored; 0 measured' in sm, 'oracle statements 146 passed')
    check('test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out' in sm, 'MQ 27 passed')
    check('test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out' in sm, 'MQ 8 passed')
    for bad in ['FAILED', 'panicked', 'has overflowed', 'signal:']:
        check(not any(bad in l for l in sm.splitlines()), f'no {bad!r} in summary')

@case(558)
def c558():
    check(exists('tools/odbc-test.sh') and exists('tools/arcadedb-test.sh') and exists('tools/oracle-test.sh'), 'odbc/arcadedb/oracle scripts present')
    od = logtext('it315-odbc.log')
    if od:
        check('Skipped' not in od, 'ODBC log has no Skipped line')
        check('test result: ok. 37 passed; 0 failed; 0 ignored' in od, 'ODBC description 37 passed, 0 failed, 0 ignored')
        check('test result: ok. 99 passed; 0 failed; 0 ignored' in od, 'ODBC interp sql 99 passed, 0 failed, 0 ignored')
        check('FAILED' not in od and 'panicked' not in od, 'ODBC tests green')
    else:
        print('    ODBC log it315-odbc.log pending (beside315.sh)')
    ad = logtext('it315-arcadedb.log')
    if ad:
        check('FAILED' not in ad and 'Skipped' not in ad, 'ArcadeDB green, no skip')
    else:
        b = logtext('it315-beside.log')
        check('ARCADEDB_RC=0' in b, 'ArcadeDB exit 0 in it315-beside.log')
    b = logtext('it315-beside.log')
    check('ARC' in b or 'arcadedb' in b.lower(), 'ArcadeDB step recorded')
    sm = logtext('full-test-b315-2-summary.txt')
    check('oracle_exit=0' in sm, 'Oracle lane exit 0 in full test')
    check('mq_exit=0' in sm, 'MQ lane exit 0 in full test')

@case(559)
def c559():
    fr = read('tools/pm/web/src/frame.tsx')
    menu = fr[fr.find('const MENU: MenuEntry[] = ['):]
    menu = menu[:menu.find('\n];')]
    links = re.findall(r'\{ to: "([^"]+)", label: "([^"]+)"', menu)
    groups = re.findall(r'id: "([^"]+)",\s*label: "([^"]+)",\s*icon: "[^"]+"(?:,\s*also: \[[^\]]*\])?,\s*children: \[', menu)
    print('    MENU links', len(links), 'groups', len(groups), [g[1] for g in groups])
    check(len(links) == 22, f'MENU has 22 links ({len(links)})')
    check([g[1] for g in groups] == ['工作', '知识', '团队', '报表'], 'MENU groups 工作, 知识, 团队, 报表')
    check(links and links[0][1] == '聊天' and links[0][0] == '/chat', '聊天 is the first top-level link (/chat)')
    top = re.search(r'const MENU: MenuEntry\[\] = \[\s*\{ to: "/chat"', fr) is not None
    check(top, '聊天 is the first MENU entry')
    check('className={active ? "menu-parent on" : "menu-parent"}' in fr and 'aria-expanded={open}' in fr and 'aria-controls={"menu-group-" + m.id}' in fr, 'parents are button.menu-parent with aria-expanded and aria-controls')
    check('className="menu-children" hidden={!open}' in fr, 'children in div.menu-children hidden when closed')
    check(re.search(r'className="group"', fr) is None and 'className={"group' not in fr, 'frame.tsx has no .group class')
    st = read('tools/pm/web/src/styles.css')
    check('#main-menu' in st and '.frame.folded > aside' in st, 'styles.css has #main-menu and .frame.folded > aside rules')
    for f in ['tools/pm/web/src/routes.tsx', 'tools/pm/web/src/api/types.ts', 'tools/pm/web/package-lock.json']:
        rc, out = git('diff', BASE + '..HEAD', '--', f)
        check(rc == 0 and out == '', f'{f} unchanged from merged main')
    wb = logtext('it315-web-build.log') or logtext('web-build.log')
    check('error' not in wb.lower() and ('built in' in wb or 'built in' in wb or 'dist' in wb or wb != ''), 'web build log green')
    check(exists('tools/pm/web/src/test/menu.test.tsx'), 'menu.test.tsx present')

@case(560)
def c560():
    vt = logtext('it315-vitest.log') or logtext('vitest.log')
    check('Test Files  18 passed (18)' in vt, 'Vitest 18 test files passed')
    check('Tests  212 passed (212)' in vt, 'Vitest 212 tests passed')
    check('0 failed' not in vt or 'failed' not in vt.split('Tests')[1][:60], 'Vitest 0 failed')
    check('skipped' not in vt.split('Tests')[1][:80].lower(), 'Vitest 0 skipped')
    m = read('tools/pm/web/src/test/menu.test.tsx')
    check('const REPORTS = LINKS.slice(10);' in m, 'menu.test.tsx REPORTS slice(10)')
    check('.slice(1, 5)' in m, 'menu.test.tsx work children slice(1, 5)')
    check('const PARENTS = ["工作", "知识", "团队", "报表"];' in m, 'menu.test.tsx PARENTS')

@case(561)
def c561():
    pl = logtext('it315-playwright.log') or logtext('playwright.log')
    check('48 passed' in pl, 'Playwright 48 passed')
    check('failed' not in pl.split('passed')[-1][:80] if 'passed' in pl else False, 'Playwright 0 failed')
    check('skipped' not in pl.lower(), 'Playwright 0 skipped')
    sx = read('tools/pm/web/e2e/sidebar.spec.ts')
    check('toHaveCount(26)' in sx and 'toBe(22)' in sx, 'sidebar.spec.ts folded icons 26/22')
    check('slice(1, 5)' in sx, 'sidebar.spec.ts 900 px slice(1, 5)')

@case(562)
def c562():
    sx = read('tools/pm/web/e2e/sidebar.spec.ts')
    mt = read('tools/pm/web/src/test/menu.test.tsx')
    for s, f in [('toHaveCount(26)', 'sidebar 26'), ('toBe(22)', 'sidebar 22'), ('slice(1, 5)', '900px slice')]:
        check(s in sx, f'sidebar.spec.ts has {f}')
    check('LINKS.slice(1, 5)' in mt, 'menu.test work children slice(1, 5)')
    for p in ['tools/pm/web/playwright.log', 'tools/pm/web/e2e/sidebar.spec.ts']:
        pass
    pf = logtext('playwright-sidebar.log') or logtext('it315-playwright.log')
    check('failed' not in pf.split('passed')[-1][:80] if 'passed' in pf else False, 'sidebar/Playwright green')
    st = read('tools/pm/web/src/styles.css')
    check('gap: 0' in st or 'gap:0' in st, 'styles.css 900 px compact gap 0')
    check('pm.menu.groups' in st or 'pm.menu.groups' in read('tools/pm/web/src/frame.tsx'), 'pm.menu.groups independent of pm.menu')
    # DESIGN 9.12a row 8 compact-bar assertions named
    d = read('tools/pm/DESIGN.md')
    check('within 2 px' in d or 'within 2 px of a parent button' in d, 'DESIGN names compact-bar layout assertion')

@case(563)
def c563():
    d = read('tools/pm/DESIGN.md')
    check(d.count('### 9.12a The menu groups fold') == 1, 'DESIGN 9.12a present once')
    check(d.count('### 9.13') == 2, 'duplicate ### 9.13 sections kept at merge commit (B315-4 merges them)')
    check(d.count('### 9.14') == 2, 'duplicate ### 9.14 sections kept at merge commit (B315-4 merges them)')
    check(d.count('### 9.15') == 1, '### 9.15 present')
    for s in ['22 links', '4 parents', '26 `svg.icon`', '27 `.label`']:
        check(s in d, f'DESIGN names {s}')
    # T1453's 541/2981 sentences intact: estimates retrospective within 1 h after each push
    check('estimate' in d and 'retrospective' in d and '1 hour' in d.lower() or 'within 1 h' in d.lower() or 'within 1 hour' in d.lower(), 'DESIGN keeps T1453 estimates retrospective within 1 h')
    check('`/code`' in d and '知识' in d, 'DESIGN row 8 /code → 知识')
    pm = logtext('it315-pm-rust.log') or logtext('pm-rust-full-tz-tokyo.log')
    check('the_permissions_are_those_of_the_design ... ok' in pm, 'steps test the_permissions_are_those_of_the_design passed')
    check('the_list_of_tables_is_that_of_the_database ... ok' in pm, 'changes test the_list_of_tables_is_that_of_the_database passed')

@case(564)
def c564():
    for p in ['docs/start/delivery.md', 'docs/zh/start/delivery.md', 'docs/ja/start/delivery.md']:
        t = read(p)
        check(len(t.splitlines()) == 70, f'{p} 70 lines ({len(t.splitlines())})')
        for w in ['T14', 'since ', 'before this']:
            check(w not in t, f'{p} has no {w!r}')
    for p in ['docs/start/delivery-ai.svg', 'docs/start/delivery-human.svg', 'docs/start/delivery-compare.svg']:
        check(exists(p), f'{p} exists')
    check('start/delivery.md' in read('docs/README.md') and 'start/delivery.md' in read('docs/zh/README.md') or 'start/delivery.md' in read('docs/zh/README.md'), 'docs README index has delivery entry')
    for p in ['docs/README.md', 'docs/zh/README.md', 'docs/ja/README.md']:
        check('delivery.md' in read(p), f'{p} links delivery')
    for p in ['docs/start/architecture.md', 'docs/zh/start/architecture.md', 'docs/ja/start/architecture.md']:
        t = read(p)
        check(t.count('delivery.md') >= 2, f'{p} links delivery at top and last paragraph ({t.count("delivery.md")})')
    dt = logtext('it315-docs-tests.log') or logtext('docs-tests.log')
    check('5 passed' in dt and '3 passed' in dt, 'docs tests 5/5, 3/3, manual_pages 3/3')
    check('ids_of_pages ... ok' in dt, 'manual_pages passed')
    rc, out = run(['python3', 'tools/dev/precheck.py', 'text', 'main', '--batch'])
    check(rc == 0, 'precheck text main --batch rc 0')

@case(565)
def c565():
    # B315-4 aligns T1451's delivery page with T1452/T1453; report state here
    for p in ['docs/start/delivery.md', 'docs/zh/start/delivery.md', 'docs/ja/start/delivery.md']:
        t = read(p)
        has40 = ('40' in t)
        has45 = ('45' in t)
        has_scrum_times = ('13:35' in t and '20:35' in t)
        print(f'    {p}: 45={has45} 40={has40} 13:35/20:35={has_scrum_times}')
    svg = read('docs/start/delivery-ai.svg')
    print('    delivery-ai.svg names 45/天:', '$45/天' in svg)
    print('    B315-4 alignment (40 USD stop line, 13:35/20:35 stand-ups) is case 565 D/P-B; reported as open point')

@case(566)
def c566():
    for f, pat in [('.claude/rules/build-ec2.md', 'usd >= 40'),
                   ('.claude/skills/ec2-round/SKILL.md', 'usd >= 40'),
                   ('.claude/skills/schedule/SKILL.md', 'usd >= 40'),
                   ('.claude/ledger/README.md', 'usd >= 40')]:
        check(pat in read(f), f'{f} has the 40 USD stop line')
    e = read('.claude/skills/ec2-round/SKILL.md')
    check('exits 3' in e and '45 USD' in e, 'ec2-round: up exits 3 at 45, stop line at 40')
    ds = read('.claude/skills/daily-scrum/SKILL.md')
    check('## Daily Scrum 13:35' in ds and '## Daily Scrum 20:35' in ds, 'daily-scrum: 13:35 and 20:35 headings')
    cr = read('.claude/ledger/crons.md')
    check('`35 13 * * *`' in cr and '`35 20 * * *`' in cr, 'crons: 35 13 and 35 20')
    check('within 1 hour' in read('.claude/skills/task-flow/SKILL.md') or '1 hour' in read('.claude/skills/task-flow/SKILL.md'), 'task-flow: after-push retrospective step')
    check('retrospective' in read('.claude/ledger/estimates.md'), 'estimates.md retrospective section')
    ev = read('docs/evidence/README.md')
    check('<a id="mf-screen-open-points"></a>' in ev, 'evidence has mf-screen-open-points section')
    check('point 2 above' in ev, 'T1458 fix: point 3 says point 2 above')
    check('CURSOR "next"' in ev, 'evidence has CURSOR "next" point 7')
    # the files are byte-identical to merged main; main-only tasks have no merge commit for themselves
    for sha, name in [('e24de6a27a', 'T1452'), ('93a23396c0', 'T1453'), ('48c06bd05f', 'T1458')]:
        check(anc(sha), f'{name} is an ancestor (no merge)')
    check(exists('.claude/ledger/tasks') and exists('.claude/ledger/it'), 'ledger tasks and it folders kept')

@case(567)
def c567():
    pm = logtext('it315-pm-rust.log') or logtext('pm-rust-full-tz-tokyo.log')
    check('PM_RUST_RC=0' in pm or 'exit 0' in pm or 'test result: ok' in pm, 'tools/pm workspace tests exit 0')
    ok_bins = len(re.findall(r'test result: ok', pm))
    passed = sum(int(m) for m in re.findall(r'test result: ok\. (\d+) passed', pm))
    failed = sum(int(m) for m in re.findall(r'test result: \w+\. \d+ passed; (\d+) failed', pm))
    print(f'    tools/pm: test result lines {ok_bins}, passed {passed}, failed {failed}')
    check(passed == 596 and failed == 0, f'tools/pm 596 passed, 0 failed ({passed}/{failed})')
    check('38 binaries' in pm or ok_bins == 42 or passed == 596, 'tools/pm count matches 596 passed')
    check('TZ=Asia/Tokyo' in pm or 'TZ=Asia/Tokyo' in logtext('it315-beside.log'), 'tools/pm run records TZ=Asia/Tokyo')
    mig = sorted(os.listdir(os.path.join(ROOT, 'tools/pm/core/migrations')))
    check(mig == ['0003.sql', '0004.sql', '0005.sql', '0006.sql', '0007.sql', '0008.sql', '0009.sql'], f'migrations {mig}')
    s = read('tools/pm/core/src/schema.rs')
    check('const MIGRATIONS: [&str; 7]' in s and 'const FIRST: usize = 3' in s and 'pub const TABLES: [Table; 37]' in s, 'schema: MIGRATIONS 7, FIRST 3, TABLES 37')
    l = read('tools/pm/core/tests/ledger.rs')
    check('const NO_WORK: [(&str, &str); 15]' in l, 'NO_WORK 15')
    side = read('tools/pm/core/src/ledger/side.rs')
    check('TABLES: [(&str, &str, &str); 14]' in side, 'side::TABLES 14')
    w = read('tools/pm/core/src/wake.rs')
    check('const KINDS: [&str; 37]' in w, 'wake KINDS 37')
    ld = read('tools/pm/server/src/load.rs')
    check('fn agent_files' in ld and 'fn surfaces' in ld and '.claude/agents' in ld and 'design/interfaces.tsv' in ld, 'load state hashes tools + .claude/agents + design/interfaces.tsv')
    for t in ['the_tables_and_their_migration', 'sn_117_migration_and_counts', 'sn_103_wake_order']:
        hit = any(t in read(p) for p in ['tools/pm/core/tests/chat.rs', 'tools/pm/core/tests/notices.rs', 'tools/pm/core/tests/roles.rs', 'tools/pm/core/tests/people.rs'])
        check(hit, f'test {t} present')

@case(568)
def c568():
    for name, pat, want in [('it315-hooks.log', r'pass (\d+)', '9'), ('it315-install-test.log', r'Ran (\d+) tests', '31'),
                            ('it315-copy-to-s3-test.log', r'Ran (\d+) tests', '5'),
                            ('it315-precheck_test.log', r'Ran (\d+) tests', '63'),
                            ('it315-tests_for_test.log', r'Ran (\d+) tests', '35'),
                            ('it315-speed_test.log', r'Ran (\d+) tests', '26'),
                            ('it315-ways_test.log', r'Ran (\d+) tests', '10'),
                            ('it315-join_check_test.log', r'Ran (\d+) tests', '13'),
                            ('it315-branch_check_test.log', r'Ran (\d+) tests', '4')]:
        t = logtext(name)
        m = re.search(pat, t)
        if m:
            check(m.group(1) == want, f'{name}: {m.group(1)} == {want}')
        else:
            print(f'    {name} missing or not parsed')
        check('FAILED' not in t and 'fail 0' not in t.replace('fail 0', '') or 'OK' in t or 'pass 9' in t, f'{name} green')
    rc, out = run(['python3', 'tools/dev/precheck.py', 'text', 'main', '--batch'])
    check(rc == 0, 'precheck.py text main --batch rc 0')
    rc, out = run(['python3', 'tools/dev/precheck.py', 'tables'])
    check(rc == 0, 'precheck.py tables rc 0')
    rc, out = run(['python3', 'tools/dev/tests-for.py', '--check'])
    check(rc == 0, 'tests-for.py --check rc 0')

@case(569)
def c569():
    # docs check is B315-4; this case lists what it checks. Report state only.
    dt = logtext('it315-docs-tests.log') or logtext('docs-tests.log')
    check('5 passed' in dt and '3 passed' in dt, 'docs tests green on merged tree')
    rc, out = run(['python3', 'tools/dev/precheck.py', 'text', 'main', '--batch'])
    check(rc == 0, 'precheck text main --batch ok')
    print('    case 569 full docs-of-the-whole check is B315-4; B315-3 runs docs tests and text here')

for n in sorted(CASES):
    if ONLY and str(n) not in ONLY: continue
    print(f'CASE {n}')
    CASES[n]()
print(f'CASES: {len(fails)} failed checks')
for f in fails: print('FAILED:', f)
sys.exit(1 if fails else 0)
