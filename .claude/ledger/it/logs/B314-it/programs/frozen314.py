"""B314 frozen-DB check (cases 520, 532): runs the merged pm-server on a copy of the live pm.db
(form 6 -> 9), backfills chart-history once, compares /api/burn with T1430-3's baseline-burn.json,
checks the without_git and missing-files paths. Run from the worktree root: python3 it314/frozen314.py"""
import json, os, shutil, sqlite3, subprocess, sys, tempfile, time, urllib.request, urllib.error, glob

ROOT = os.path.abspath('.')
BASE = process_base = 'ad2652a399'
def find_server():
    for p in [os.environ.get('PM_SERVER', ''), os.path.expanduser('~/t/debug/pm-server'),
              os.path.join(ROOT, 'tools/pm/target/debug/pm-server'), os.path.join(ROOT, 'target/debug/pm-server')]:
        if p and os.path.isfile(p): return p
    hits = glob.glob(os.path.expanduser('~/t*/debug/pm-server')) + glob.glob(os.path.join(ROOT, '**/target/debug/pm-server'), recursive=True)
    if hits: return hits[0]
    raise SystemExit('no pm-server binary found')
SERVER = find_server()
print('server', SERVER)
work = tempfile.mkdtemp(prefix='b314-frozen-')
port = 8767
def get(path):
    try:
        with urllib.request.urlopen(f'http://127.0.0.1:{port}{path}', timeout=60) as r:
            return r.status, r.read()
    except urllib.error.HTTPError as e:
        return e.code, e.read()

def start(db, repo, tag):
    pool = os.path.join(work, 'pool-' + tag); spool = os.path.join(work, 'spool-' + tag); chat = os.path.join(work, 'chat-' + tag)
    for d in (pool, spool, chat): os.makedirs(d, exist_ok=True)
    logp = os.path.join(work, 'server-' + tag + '.log')
    log = open(logp, 'w')
    proc = subprocess.Popen([SERVER, '--db', db, '--port', str(port), '--repository', repo, '--pool', pool, '--spool', spool, '--chat', chat],
                            stdout=log, stderr=subprocess.STDOUT, cwd=work)
    for _ in range(120):
        if proc.poll() is not None: break
        try:
            s, _b = get('/api/health')
            if s == 200: return proc, log, logp
        except Exception: pass
        time.sleep(0.5)
    log.flush(); print(open(logp).read()[-1500:])
    proc.kill(); raise SystemExit('server did not start: ' + tag)

def stop(proc, log):
    proc.terminate()
    try: proc.wait(timeout=10)
    except Exception: proc.kill()
    log.close()

fails = []
def check(ok, msg):
    print(('ok   ' if ok else 'FAIL ') + msg)
    if not ok: fails.append(msg)

frozen_gz = os.path.join(ROOT, 'it314/frozen.db.gz')
baseline_path = os.path.join(ROOT, 'it314/baseline-burn.json')

# throwaway clone with main at the merge base ad2652a399 (tasks last committed 01-01 13:54; 179 hour points, 1412 items)
repo = os.path.join(work, 'repo')
subprocess.run(['git', 'clone', '-q', '--shared', '--no-checkout', ROOT, repo], check=True)
subprocess.run(['git', '-C', repo, 'update-ref', 'refs/heads/main', BASE], check=True)
subprocess.run(['git', '-C', repo, 'sparse-checkout', 'init', '--no-cone'], check=True)
subprocess.run(['git', '-C', repo, 'sparse-checkout', 'set', '/*', '!/reference/'], check=True)
subprocess.run(['git', '-C', repo, 'checkout', '-q', '-f', 'main'], check=True)
CONFIG = ['.claude/agents', 'tools/pm/workflow.toml', 'tools/pm/roles.toml', 'tools/pm/people.toml',
          'tools/pm/private-words.txt', 'tools/pm/epics.toml', 'tools/pm/machines.toml',
          'tools/pm/templates', 'tools/pm/checks', 'design/interfaces.tsv']
def config_repo(target, with_tasks):
    os.makedirs(target)
    for item in CONFIG:
        src = os.path.join(repo, item)
        dst = os.path.join(target, item)
        if not os.path.exists(src): continue
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        if os.path.isdir(src): shutil.copytree(src, dst)
        else: shutil.copy2(src, dst)
    for d in ('.claude/ledger/selfcheck', '.claude/ledger/it'):
        os.makedirs(os.path.join(target, d), exist_ok=True)
    open(os.path.join(target, 'README'), 'w').write('x\n')
    subprocess.run(['git', '-C', target, 'init', '-q', '-b', 'main'], check=True)
    subprocess.run(['git', '-C', target, '-c', 'user.email=a@b', '-c', 'user.name=a', 'add', '.'], check=True)
    subprocess.run(['git', '-C', target, '-c', 'user.email=a@b', '-c', 'user.name=a', 'commit', '-q', '-m', 'x'], check=True)
    if with_tasks:
        shutil.copytree(os.path.join(repo, '.claude/ledger/tasks'), os.path.join(target, '.claude/ledger/tasks'))
    return target
print('repository clone at', subprocess.run(['git', '-C', repo, 'rev-parse', '--short', 'main'], capture_output=True, text=True).stdout.strip(),
      'tasks files', sum(len(f) for _r, _d, f in os.walk(os.path.join(repo, '.claude/ledger/tasks'))))

# --- 1. fresh live-DB copy (form 6): backfill, burn baseline
db = os.path.join(work, 'frozen.db')
subprocess.run(['gzip', '-dc', frozen_gz], stdout=open(db, 'wb'), check=True)
c = sqlite3.connect(db)
form0 = c.execute('pragma user_version').fetchone()[0]
chg0, maxseq0 = c.execute('select count(*), max(seq) from change').fetchone()
ch_hist0 = c.execute("select count(*) from setting where name='chart-history'").fetchone()[0]
c.close()
print(f'copy before: user_version={form0} changes={chg0} max_seq={maxseq0} chart-history setting={ch_hist0}')
check(form0 == 6, 'copy is form 6 (live DB)')
check(ch_hist0 == 0, 'copy has no chart-history setting before')
proc, log, logp = start(db, repo, 'a')
s, burn1 = get('/api/burn')
check(s == 200, f'/api/burn first status {s} bytes {len(burn1)}')
s, burn2 = get('/api/burn')
check(s == 200, f'/api/burn second status {s}')
for ep in ('health', 'ages', 'estimates', 'load', 'path', 'wbs', 'returns', 'cost', 'board', 'backlog'):
    s, b = get('/api/' + ep); check(s == 200, f'/api/{ep} status {s} bytes {len(b)}')
s, t = get('/api/time')
try: tj = json.loads(t); check(s == 200 and tj.get('forecast') is None, f"/api/time status {s} forecast {tj.get('forecast')!r}")
except Exception as e: check(False, f'/api/time bad: {e}')
stop(proc, log)
burn = json.loads(burn1)
base = json.load(open(baseline_path))
F = {p['at']: p for p in burn['points']}; L = {p['at']: p for p in base['points']}
common = sorted(set(F) & set(L)); last = burn['points'][-1]['at']
hist = [at for at in common if at < last]
print(f'live_baseline_points={len(base["points"])} frozen_points={len(burn["points"])} common={len(common)} historical_compared={len(hist)}')
def walk(a, c, path, acc, diffs):
    if isinstance(a, dict) and isinstance(c, dict):
        for k in sorted(set(a) | set(c)): walk(a.get(k), c.get(k), path + '.' + k, acc, diffs)
    elif isinstance(a, (int, float)) and isinstance(c, (int, float)):
        d = abs(a - c); acc[path] = max(acc.get(path, 0), d)
        if round(d, 6) > 0.01: diffs.append((path, d))
    elif a != c: diffs.append((path, 'noneq'))
for which in ('all', 'high'):
    acc = {}; diffs = []
    for at in hist: walk(L[at][which], F[at][which], which, acc, diffs)
    print(which, 'max_abs_diff', max(acc.values()) if acc else None, 'diffs_gt_0.01', len(diffs), 'fields', sorted({d[0] for d in diffs})[:12])
    if which == 'all': check(len(hist) >= 179 and (max(acc.values()) if acc else 0) <= 0.0100001, f'all historical within 0.01 ({len(hist)} points)')
    else: print('high_series_note: differs by design (DB priority high, high (Japanese), 1)')
print('frozen_last_all', json.dumps(burn['points'][-1]['all'], sort_keys=True))
print('frozen_last_high', json.dumps(burn['points'][-1]['high'], sort_keys=True))
print('frozen_last_high_done', burn['points'][-1]['high']['states']['done'], 'baseline_last_high_done', base['points'][-1]['high']['states']['done'])
c = sqlite3.connect(db)
form1 = c.execute('pragma user_version').fetchone()[0]
chg1 = c.execute('select count(*) from change').fetchone()[0]
rows = c.execute("select name, version, length(text) from setting where name='chart-history'").fetchall()
seqs = c.execute("select seq, verb from change where verb='chart_history'").fetchall()
text = c.execute("select text from setting where name='chart-history'").fetchone()[0]
d = json.loads(text)
print(f'after: user_version={form1} changes={chg1} setting={rows} chart_history_rows={seqs}')
print('chart_history keys', sorted(d.keys()), 'points', len(d['points']), 'base_seq', d.get('base_seq'), 'base_items', len(d.get('base', [])), 'without_git', d.get('without_git'))
check(form1 == 9, 'migrated to form 9')
check(len(rows) == 1 and len(seqs) == 1, 'chart-history stored once (one setting row, one chart_history change row)')
check(len(d['points']) == 179, f"points {len(d['points'])} == 179")
check(len(d.get('base', [])) >= 1412, f"base items {len(d.get('base', []))} (DB issues at base_seq; 1436 with the 12:02 live copy, 1412 at T1430-3 00:42 snapshot)")
print('base_seq', d.get('base_seq'), '(live copy has more changes than T1430-3 00:42 snapshot 11751)')
c.close()

# --- 2. without_git: old task files present, no git history of them
repo2 = config_repo(os.path.join(work, 'repo2'), True)
db2 = os.path.join(work, 'frozen2.db')
subprocess.run(['gzip', '-dc', frozen_gz], stdout=open(db2, 'wb'), check=True)
proc, log, logp = start(db2, repo2, 'b')
s, b2 = get('/api/burn'); check(s == 200, f'without_git /api/burn status {s}')
s, b2p = get('/api/path'); check(s == 200, f'without_git /api/path status {s}')
s, b2w = get('/api/wbs'); check(s == 200, f'without_git /api/wbs status {s}')
stop(proc, log)
c = sqlite3.connect(db2)
row = c.execute("select text from setting where name='chart-history'").fetchone()
print('without_git setting:', (row[0][:200] if row else None))
check(row is not None and 'without_git' in row[0], 'without_git recorded in setting')
c.close()

# --- 3. old task files absent: unavailable, charts refuse
repo3 = config_repo(os.path.join(work, 'repo3'), False)
db3 = os.path.join(work, 'frozen3.db')
subprocess.run(['gzip', '-dc', frozen_gz], stdout=open(db3, 'wb'), check=True)
proc, log, logp = start(db3, repo3, 'c')
s, b3 = get('/api/burn'); check(s != 200 and (b'not_backfilled' in b3 or b'backfill' in b3 or b'tasks' in b3), f'absent files /api/burn status {s} body {b3[:160]!r}')
stop(proc, log)

shutil.rmtree(work, ignore_errors=True)
print('fails', len(fails))
for f in fails: print('FAILED:', f)
sys.exit(1 if fails else 0)
