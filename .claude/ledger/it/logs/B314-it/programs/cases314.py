"""B314 integration cases 516-537 on the merged tree (merge-20270102-b314). Run from the worktree root:
python3 -B it314/cases314.py [numbers]. Checks the tree, the git history and runs the quick text/tool checks.
The suites and lanes (T, V, E, N, H, P, F, ODBC, ArcadeDB, frozen DB) are run by beside314.sh."""
import os, re, subprocess, sys, json
ROOT = os.path.abspath('.')
ONLY = set(sys.argv[1:])
fails = []
def check(ok, msg):
    print(('  ok   ' if ok else '  FAIL ') + msg)
    if not ok: fails.append(msg)
def read(p):
    try: return open(os.path.join(ROOT, p), encoding='utf8', errors='replace').read()
    except Exception: return ''
def exists(p): return os.path.exists(os.path.join(ROOT, p))
def run(cmd, cwd=ROOT, timeout=600):
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout + p.stderr
def git(*a):
    p = subprocess.run(['git', '-C', ROOT, *a], capture_output=True, text=True)
    return p.returncode, p.stdout
def cuid(prefix):
    ids = re.findall(r'\b' + prefix + r'-\d{3}\b', read('tools/pm/DESIGN.md'))
    return len(set(ids)), sorted(set(ids))[:2], sorted(set(ids))[-2:]
CASES = {}
def case(n):
    def deco(f):
        CASES[n] = f; return f
    return deco

@case(516)
def c516():
    mig = sorted(os.listdir(os.path.join(ROOT, 'tools/pm/core/migrations')))
    check(mig == ['0003.sql', '0004.sql', '0005.sql', '0006.sql', '0007.sql', '0008.sql', '0009.sql'], f'migrations {mig}')
    s = read('tools/pm/core/src/schema.rs')
    check('const MIGRATIONS: [&str; 7]' in s and 'const FIRST: usize = 3' in s and 'pub const TABLES: [Table; 37]' in s, 'schema: MIGRATIONS 7, FIRST 3, TABLES 37')
    l = read('tools/pm/core/tests/ledger.rs')
    check('const NO_WORK: [(&str, &str); 15]' in l, 'NO_WORK [(&str,&str);15]')
    if 'const NO_WORK' in l:
        block = l[l.index('const NO_WORK'):l.index('const NO_WORK') + 1300]
        check(block.find('surface_submit') < block.find('chat_channel') and 'surface_submit' in block and 'surface_notice' in block, 'NO_WORK surface entries before seven chat')
    side = read('tools/pm/core/src/ledger/side.rs')
    check('TABLES: [(&str, &str, &str); 14]' in side, 'side::TABLES 14')
    els = side[side.find('let elsewhere'):side.find('let elsewhere') + 700]
    check('surface_submit' in els and 'surface_notice' in els and 'chat_channel' not in els, 'elsewhere has surface entries, not chat')
    w = read('tools/pm/core/src/wake.rs')
    check('const KINDS: [&str; 37]' in w, 'wake KINDS 37')
    m = re.search(r'const KINDS: \[&str; 37\] = \[(.*?)\];', w, re.S)
    if m:
        order = re.findall(r'"([A-Z-]+)"', m.group(1))
        idx = {k: i for i, k in enumerate(order)}
        check(len(order) == 37, f'KINDS {len(order)} entries')
        for a, b, c in [('WORKFLOW', 'SURFACES', 'PEOPLE'), ('RESUME', 'CHAT', 'CHAT-UNPLACED'), ('CHAT-UNPLACED', 'DEAD-RUN', None),
                        ('COPY', 'FILES', 'REPORTS'), ('REPORTS', 'SEARCH', None), ('STALE', 'NO-REPORT', 'UNPLACED'), ('UNPLACED', 'BOX', None),
                        ('NOBODY', 'SURFACE', 'CLOSE')]:
            if c: ok = idx[a] < idx[b] < idx[c]
            else: ok = idx[a] < idx[b]
            check(ok, f'KINDS order {a}<{b}' + (f'<{c}' if c else ''))
    ld = read('tools/pm/server/src/load.rs')
    check('fn agent_files' in ld and 'fn surfaces' in ld and '.claude/agents' in ld and 'design/interfaces.tsv' in ld, 'load state hashes tools + .claude/agents + design/interfaces.tsv')
    chat = read('tools/pm/core/tests/chat.rs')
    check('user_version' in chat and '0009.sql' in chat and 'the_tables_and_their_migration' in chat and 'conductor_user_and_old_hello' in chat, 'chat.rs tests updated to 9/0009')
    n = read('tools/pm/core/tests/notices.rs')
    check('sn_117_migration_and_counts' in n and 'sn_103_wake_order' in n and '37' in n, 'notices.rs sn_117/sn_103 updated')
    for t in ['the_files_come_to_a_database_in_use', 'the_list_of_tables_is_that_of_the_database', 'the_permissions_are_those_of_the_design']:
        hit = any(t in read(p) for p in ['tools/pm/core/src/schema.rs', 'tools/pm/core/tests/schema.rs', 'tools/pm/core/tests/changes.rs', 'tools/pm/core/tests/steps.rs'])
        check(hit, f'test {t} present')
    roles = read('tools/pm/roles.toml')
    check('file' in roles and 'helper' in roles, 'roles.toml keeps helper and file sets')

@case(517)
def c517():
    pairs = [('tools/pm/core/migrations/0006.sql', '96f270317f:tools/pm/core/migrations/0006.sql'),
             ('tools/pm/core/migrations/0007.sql', '2516f0fbd1:tools/pm/core/migrations/0006.sql'),
             ('tools/pm/core/migrations/0008.sql', 'ddce1c8423:tools/pm/core/migrations/0006.sql'),
             ('tools/pm/core/migrations/0009.sql', '37e3635a40:tools/pm/core/migrations/0007.sql')]
    for a, b in pairs:
        r1, x = git('show', f'HEAD:{a}'); r2, y = git('show', b)
        check(r1 == 0 and r2 == 0 and x == y and len(x) > 100, f'{a} == {b}')
    c6 = read('tools/pm/core/migrations/0006.sql')
    check('role' in c6 and 'agent' in c6 and 'builtin' in c6, '0006 has role.agent/role.builtin/agent')
    r1, x = git('show', 'HEAD:tools/pm/core/migrations/0007.sql')
    check('file_counted' in x and 'entry' in x, '0007 has file/file_counted/entry')
    r1, x = git('show', 'HEAD:tools/pm/core/migrations/0008.sql')
    check('surface_submit' in x and 'surface_notice' in x, '0008 has surface tables')
    r1, x = git('show', 'HEAD:tools/pm/core/migrations/0009.sql')
    check(x.count('CREATE TABLE') >= 7 and 'chat_' in x, '0009 has seven chat tables')
    for f in ['tools/pm/core/tests/roles.rs', 'tools/pm/core/tests/people.rs']:
        check(exists(f), f'{f} present')

@case(518)
def c518():
    src = {}
    for root, _d, files in os.walk(os.path.join(ROOT, 'tools/pm')):
        if '/target' in root or '/node_modules' in root: continue
        for f in files:
            if f.endswith('.rs'):
                p = os.path.join(root, f)
                try: src[os.path.relpath(p, ROOT)] = open(p, encoding='utf8', errors='replace').read()
                except Exception: pass
    allrs = '\n'.join(src.values())
    for word in ['SurfaceInvalid', 'ThreadOnly', 'TooFast', 'TooLong', 'TooLarge', 'WrongKind', 'FilesFull']:
        check(word in allrs, f'refusal code {word} present')
    check(re.search(r'waivers,\s+changes,\s+notices', allrs) is not None, 'with= refusal message lists files and notices')
    check('pub chat:' in allrs or 'chat: PathBuf' in allrs or 'pub chat' in allrs, 'Paths.chat present')
    check('files: PathBuf' in allrs or 'pub files' in allrs, 'Places.files present')
    check('logs: Vec' in allrs or 'logs:' in allrs, 'Submit logs field present')
    check('told_from' in allrs, 'told_from field present')
    check("session:" in allrs and ('agent:' in allrs or 'agent: Option' in allrs), 'Hello session / Dispatch agent present')

@case(519)
def c519():
    for f, kind, need in [('tools/pm/core/tests/notices.rs', 'test', 57), ('tools/pm/core/tests/chat.rs', 'test', 49),
                          ('tools/pm/core/tests/mentions.rs', 'test', 4), ('tools/pm/cli/tests/notices.rs', 'test', 7)]:
        t = read(f); n = len(re.findall(r'#\[(?:tokio::)?test\]', t))
        check(n >= need, f'{f}: {n} tests >= {need}')
    for f in ['tools/pm/server/tests/notices.rs', 'tools/pm/core/tests/files.rs', 'tools/pm/server/tests/chat.rs']:
        check(exists(f), f'{f} present')
    s = read('tools/pm/server/tests/notices.rs') + read('tools/pm/core/tests/notices.rs')
    check('try_invalid' in s, 'try_invalid test present')
    check('surface_invalid' in s or 'SurfaceInvalid' in s, 'surface_invalid checked')
    ch = read('tools/pm/core/tests/chat.rs')
    check('notice' in ch, 'chat notice test present')

@case(520)
def c520():
    charts = read('tools/pm/core/src/charts.rs')
    tests = charts + read('tools/pm/core/tests/charts.rs') + read('tools/pm/core/tests/leads.rs')
    for t in ['the_history_of_the_old_files_is_kept_once', 'no_git_history_of_old_task_files_records_without_git',
              'missing_old_files_or_git_refuse_rather_than_change_the_figures', 'a_history_which_cannot_be_read_is_told']:
        check(t in tests, f'chart test {t} present')
    # no present() git read in Reader::ages/tree_of/wbs
    body = charts
    for fn in ['fn ages', 'fn tree_of', 'fn wbs']:
        i = body.find(fn)
        if i >= 0:
            seg = body[i:i + 2500]
            check('.present()' not in seg and 'present()' not in seg, f'{fn} has no present() git read')
    check("chat" in charts or 'ignored' in charts or "filter" in charts, 'change replay filters new tables (see workspace tests)')

@case(521)
def c521():
    b = read('tools/pm/core/src/backup.rs')
    check('files' in b and 'Restored' in b and 'without_content' in b, 'backup/restore carries files and without_content')
    check(exists('tools/pm/copy_to_s3_test.py'), 'copy_to_s3_test.py present')
    l = read('tools/pm/core/tests/ledger.rs')
    check('backup' in l and ('files' in l), 'backup tests in ledger.rs')

@case(522)
def c522():
    d = read('tools/pm/DESIGN.md')
    for sec in ['### 2.7', '## 7.9', '## 7.10', '## 9.12', '9.12a', '9.13', '9.14', '9.15', '## 16', '## 17', '## 18']:
        check(sec in d, f'DESIGN has {sec}')
    for word in ['0009', '[&str; 7]', '`user_version` 9', '[Table; 37]', 'NO_WORK', 'KINDS', '37']:
        check(word in d, f'DESIGN mentions {word}')
    tf = read('.claude/skills/task-flow/SKILL.md')
    check('once T1448 lands' not in tf and tf.count('notice') >= 3, 'task-flow skill: T1448 lines, no stale sentence')
    ps = read('.claude/skills/pm-service/SKILL.md')
    check(ps.lower().count('chat') >= 3, 'pm-service skill has chat lines')
    tw = read('.claude/skills/task-work/SKILL.md')
    check('Public surface' in tw and 'surface:' in tw, 'task-work Public surface section')
    i = d.find('## 18.7')
    if i >= 0:
        blk = re.search(r'```[a-z]*\n(Public surface.*?)\n```', d[i:], re.S)
        if blk:
            for line in blk.group(1).splitlines():
                if line.startswith('- surface:'):
                    check(line in tw, 'task-work block matches DESIGN 18.7 line: ' + line[:60])

@case(523)
def c523():
    for name, args, want in [('tests-for --check', ['python3', 'tools/dev/tests-for.py', '--check'], 'every source file has its tests'),
                             ('precheck tables', ['python3', 'tools/dev/precheck.py', 'tables'], ''),
                             ('precheck mapped main', ['python3', 'tools/dev/precheck.py', 'mapped', 'main'], ''),
                             ('precheck text main --batch', ['python3', 'tools/dev/precheck.py', 'text', 'main', '--batch'], '')]:
        rc, out = run(args)
        print(f'    [{name}] rc={rc} tail: ' + ' | '.join(out.strip().splitlines()[-2:])[:200])
        check(rc == 0, f'{name} rc 0')
        if want: check(want in out, f'{name} output has {want!r}')
    check(exists('tools/dev/speed_test.py'), 'speed_test.py present')

@case(524)
def c524():
    c = read('tools/pm/cli/tests/commands.rs')
    check('const GROUPS: [&str; 9]' in c and 'const WITHOUT_TOKEN: [&str; 34]' in c, 'GROUPS 9 / WITHOUT_TOKEN 34')
    t = read('tools/pm/cli/tests/commands.txt')
    for cmd in ['pm chat', 'pm files', 'pm file get', 'pm notices', 'pm stats', 'pm report', 'pm path', 'pm tree']:
        check(cmd in t, f'commands.txt has {cmd}')
    check(exists('tools/pm/cli/tests/notices.rs'), 'cli notices tests present')

@case(525)
def c525():
    tr = read('tools/pm/web/dev/trial.py')
    for s in ['/api/chat', '/api/code', '/api/file', 'surface_notices', 'relevant_notices']:
        check(s in tr, f'trial.py has {s}')
    for spec in ['sidebar.spec.ts', 'write.spec.ts', 'chat.spec.ts', 'code.spec.ts', 'notices.spec.ts']:
        check(exists('tools/pm/web/e2e/' + spec), f'e2e {spec} present')

@case(526)
def c526():
    fr = read('tools/pm/web/src/frame.tsx')
    m = re.search(r'const MENU = \[(.*?)\n\] as const;', fr, re.S)
    if m:
        items = re.findall(r'label:\s*"([^"]+)"', m.group(1))
        print('    MENU labels:', len(items), items[:6])
        check(len(items) == 22, f'MENU has 22 entries ({len(items)})')
        for nm in ['聊天', '代码']:
            check(nm in items, f'MENU has {nm}')
        if '聊天' in items and '首页' in items: check(items.index('聊天') == items.index('首页') + 1, '聊天 after 首页')
        if '代码' in items and '工作流' in items: check(items.index('代码') < items.index('工作流'), '代码 before 工作流')
    else:
        check(False, 'MENU block not parsed')
    rt = read('tools/pm/web/src/routes.tsx')
    check('/code' in rt and 'CodeSearch' in rt or 'lazy(' in rt and 'code' in rt, 'routes has lazy /code')
    check('Chat' in read('tools/pm/web/src/api/types.ts') and 'SurfaceNotice' in read('tools/pm/web/src/api/types.ts'), 'types.ts has Chat/SurfaceNotice')
    check('monaco' in read('tools/pm/web/package.json').lower(), 'package.json has monaco')

@case(527)
def c527():
    for f in ['tools/pm/web/dev/files.py', 'tools/pm/web/dev/files_test.py', 'tools/pm/web/dev/knowledge.py', 'tools/pm/web/dev/knowledge_test.py', 'tools/pm/web/dev/ledger.py', 'tools/pm/web/dev/ledger_more.py', 'tools/pm/web/dev/ledger_charts.py']:
        check(not exists(f), f'{f} absent')
    web_src = '\n'.join(read(os.path.join(r, f)) for r, _d, fs in os.walk(os.path.join(ROOT, 'tools/pm/web/src')) for f in fs if f.endswith(('.ts', '.tsx'))) if exists('tools/pm/web/src') else ''
    check('工作树里没有这个文件' not in web_src and '工作树里没有这个文件' not in read('tools/pm/web/dev/trial.py'), 'no old working-tree message left')
    sm = read('tools/pm/server/src/main.rs')
    check('--lsp' in sm and '--cobaltite' in sm, 'server args --lsp --cobaltite')
    check(exists('tools/pm/server/tests/code.rs') and exists('tools/pm/server/tests/lsp.rs'), 'server code/lsp tests present')

@case(528)
def c528():
    rows = read('design/interfaces.tsv').strip().splitlines()
    check(len(rows) >= 64, f'interfaces.tsv lines {len(rows)}')
    if rows: check(rows[0].split('\t').__len__() == 6, 'interfaces.tsv six columns')
    for surf in ['ir.model', 'ir.lower.recursion', 'messages.three_ways']:
        check(any(r.startswith(surf + '\t') for r in rows), f'interfaces row {surf}')
    check('--test-data' in read('tools/pm/server/src/main.rs'), 'server --test-data present')
    check(exists('tools/pm/web/src/test/notices.test.tsx') and exists('tools/pm/web/e2e/notices.spec.ts'), 'web notices tests present')

@case(529)
def c529():
    inst = read('tools/pm/install.sh')
    check('reports' in inst and re.search(r'mkdir -p -m 700 "\$home/reports"', inst) is not None, 'install.sh makes reports 0700')
    check('pm-report' not in inst, 'pm-report.mjs not copied by install.sh')
    check(exists('tools/pm/hooks/pm-report.mjs') and exists('tools/pm/hooks/pm-report.test.mjs'), 'pm-report hook + test present')
    check(exists('tools/pm/checks/proof.py'), 'checks/proof.py present')
    check('files' in read('tools/pm/core/src/ledger/side.rs'), 'side.rs files')

@case(530)
def c530():
    inst = read('tools/pm/install.sh')
    check('chat' in inst and '700' in inst, 'install.sh chat folder 0700')
    check(exists('tools/pm/hooks/pm-chat.mjs') and exists('tools/pm/hooks/pm-chat.test.mjs'), 'pm-chat hook + test present')
    ch = read('tools/pm/core/tests/chat.rs')
    check('chat_never_leaves_the_database' in ch, 'chat_never_leaves_the_database test present')
    check('told_from' in ch or 'told_from' in read('tools/pm/core/tests/steps.rs') or 'told_from' in read('tools/pm/server/tests/change.rs') or 'told_from' in read('tools/pm/core/tests/planning.rs') or 'told_from' in read('tools/pm/core/src/lib.rs'), 'told_from covered')

@case(531)
def c531():
    d = read('tools/pm/DESIGN.md')
    check('SN-001 to SN-167' in d, 'DESIGN names SN-001 to SN-167')
    nt = read('tools/pm/core/tests/notices.rs')
    for t in ['sn_132', 'sn_133', 'sn_135', 'sn_136', 'sn_137', 'sn_138', 'sn_128', 'sn_090', 'sn_091', 'sn_095']:
        check(t in nt, f'notices test {t} present')
    for f in ['tools/pm/server/tests/notices.rs', 'tools/pm/cli/tests/notices.rs']:
        check(exists(f), f'{f} present')

@case(532)
def c532():
    for f in ['compare.py', 'compare_test.py', 'units/pm-compare.service', 'units/pm-compare.timer', 'SWITCH.md', 'studies/board_today.py',
              'tools/pm/web/dev/ledger.py', 'tools/pm/web/dev/ledger_more.py', 'tools/pm/web/dev/ledger_charts.py', 'tools/pm/web/dev/files.py', 'tools/pm/web/dev/knowledge.py']:
        check(not exists(f), f'{f} absent')
    sm = read('tools/pm/server/src/main.rs')
    check('--write-ledger' in sm and 'inert' in sm, '--write-ledger accepted inert')
    d = read('tools/pm/DESIGN.md')
    for sec in ['## 7.8', '## 8.2', '## 11.7', '## 11.8', '## 12']:
        check(sec in d, f'DESIGN {sec} present')
    check('switch-back' in sm, 'switch-back command present')

@case(533)
def c533():
    check(exists('apps/cobaltite-cli/tests/openesql_null.rs'), 'openesql_null.rs present')
    cases = read('apps/cobaltite-cli/tests/openesql_null_cases.txt') or read('apps/cobaltite-cli/tests/openesql_null_cases.txt')
    t = read('design/cases/openesql-null.tsv')
    ids = re.findall(r'ONI-\d{3}', t)
    print('    ONI ids', len(ids), len(set(ids)))
    check(len(set(ids)) >= 68, 'ONI-001..068 in design/cases/openesql-null.tsv')
    g = read('docs/using/input/openesql.md')
    check('null-without-an-indicator' in g or 'NULL without an indicator' in g or 'not known' in g, 'guide has OpenESQL null section')

@case(534)
def c534():
    en = read('docs/using/input/openesql.md') + read('docs/using/other-results.md')
    check('null-without-an-indicator' in en, 'en guide anchor/message present')
    for l in ['zh/', 'ja/']:
        z = read(f'docs/{l}using/input/openesql.md') + read(f'docs/{l}using/other-results.md')
        check('openesql' in z or 'OpenESQL' in z, f'{l} guide present')
    check(exists('docs/evidence/sql.md'), 'docs/evidence/sql.md present')
    check(exists('design/openesql-null.md'), 'design/openesql-null.md present')

@case(535)
def c535():
    rc, out = run(['python3', 'tools/dev/precheck.py', 'tables']); check(rc == 0, 'precheck tables rc 0')
    rc, out = run(['python3', 'tools/dev/tests-for.py', '--check']); check(rc == 0, 'tests-for --check rc 0')
    rc, out = run(['python3', 'tools/dev/precheck.py', 'mapped', 'main']); check(rc == 0, 'precheck mapped main rc 0 (batch diff)')
    print('    mapped lines:', len(out.splitlines()))
    t = read('design/cases/openesql-null.tsv')
    check(len(set(re.findall(r'ONI-\d{3}', t))) >= 68, 'ONI table rows')

@case(536)
def c536():
    check(exists('tools/odbc-test.sh') and exists('tools/arcadedb-test.sh'), 'odbc/arcadedb scripts present')
    check(exists('tools/oracle-test.sh'), 'oracle script present')
    # lanes run beside: see beside314 log; full test summary in B314-logs

@case(537)
def c537():
    rc, log = git('log', '--all', '--format=%B')
    check('Results-of-batch: 313' not in log, 'no commit has Results-of-batch: 313')
    rc, body = git('log', '-1', '--format=%B', 'HEAD')
    check('Results-of-batch: 314' in body and 'Results of run after batch 314' in body, 'HEAD is Results of run after batch 314 with trailer 314')
    t = read('apps/cobaltite-cli/tests/three_ways/results.tsv')
    lines = t.splitlines()
    check(lines and lines[0].startswith('# What `run` does'), 'results.tsv header comment')
    check(len(lines) > 60000, f'results.tsv has {len(lines)} lines')
    rc, out = git('show', 'main:apps/cobaltite-cli/tests/three_ways/results.tsv')
    rc2, old = git('show', '362ec35316:apps/cobaltite-cli/tests/three_ways/results.tsv')
    check(rc == 0 and rc2 == 0 and out == old, f"main's results.tsv is still the batch-311 list ({len(out.splitlines())} lines)")
    logp = os.environ.get('B314_RESULTS_LOG') or 'it314/results-run-after-list.log'
    if logp and os.path.exists(os.path.join(ROOT, logp)):
        p = subprocess.run(['python3', 'tools/dev/precheck.py', 'results', 'main', '--batch'], cwd=ROOT, stdin=open(os.path.join(ROOT, logp)), capture_output=True, text=True)
        print('    precheck results --batch rc', p.returncode, 'tail:', ' | '.join((p.stdout + p.stderr).strip().splitlines()[-2:])[:200])
        check(p.returncode == 0, 'precheck.py results main --batch rc 0 on the results_of_run log')
    else:
        print('    precheck.py results main --batch checked in beside314 (needs the results_of_run log)')

for n in sorted(CASES):
    if ONLY and str(n) not in ONLY: continue
    print(f'CASE {n}')
    CASES[n]()
print(f'CASES: {len(fails)} failed checks')
for f in fails: print('FAILED:', f)
sys.exit(1 if fails else 0)
