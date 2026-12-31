#!/usr/bin/env python3
"""Tasks which need the PM now; run at every progress report and dispatch round.

Lists, one line each:
  BLOCKED         state blocked (must get a decision, an owner or a drop in this round)
  STALE           state running/study/design/code/unit/review, updated and no gate line for over STALE_MIN minutes
  READY-TO-CLOSE  all four loops passed but the file is still in tasks/ (state not merged/dropped)
  MOVE-TO-DONE    state merged/dropped but the file is still in tasks/
  BAD-STATE       in tasks/done/ with a state other than merged/dropped
  DISPATCH        planned, priority high, all depends merged/dropped (starter list, top by estimate)
"""
import glob, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
STALE_MIN = int(os.environ.get('WAKE_STALE_MIN', '120'))
NOW = time.time()

def front(path):
    s = open(path, errors='replace').read(4000)
    def f(k):
        m = re.search(r'^' + k + r':\s*(.*)$', s, re.M)
        return m.group(1).strip() if m else ''
    return f

def ts(text):
    m = re.match(r'(\d{4})-(\d{2})-(\d{2})(?:[ T](\d{2}):(\d{2}))?', text or '')
    if not m:
        return None
    y, mo, d = int(m.group(1)), int(m.group(2)), int(m.group(3))
    h, mi = (int(m.group(4)), int(m.group(5))) if m.group(4) else (0, 0)
    try:
        return time.mktime((y, mo, d, h, mi, 0, 0, 0, -1))
    except Exception:
        return None

# last gate event time and passed loops per task
last_gate, passed = {}, {}
gates = os.path.join(HERE, 'gates.tsv')
if os.path.exists(gates):
    for line in open(gates, errors='replace'):
        c = line.rstrip('\n').split('\t')
        if len(c) < 5:
            continue
        t = c[1]
        tt = ts(c[0])
        if tt and tt > last_gate.get(t, 0):
            last_gate[t] = tt
        if c[2] == 'pass' and c[3] in ('study', 'design', 'code', 'unit'):
            passed.setdefault(t, set()).add(c[3])

tasks = []
for p in sorted(glob.glob(os.path.join(HERE, 'tasks', '*.md'))):
    f = front(p)
    tasks.append((p, f))
done = [(p, front(p)) for p in sorted(glob.glob(os.path.join(HERE, 'tasks', 'done', '*.md')))]

def state_of(f):
    st = f('state') or ''
    return {'planned': 'todo', 'open': 'todo', 'running': 'doing', 'review': 'doing',
            'ready-to-merge': 'merge-queue', 'waiting': 'blocked', 'merged': 'done'}.get(st, st)

merged_states = ('done', 'dropped')

out = []
for p, f in tasks:
    t = f('id') or os.path.basename(p).split('-')[0]
    st = state_of(f)
    name = os.path.basename(p)
    up = ts(f('updated'))
    if st == 'blocked':
        out.append(f"BLOCKED        {t} {name} progress={f('progress')} updated={f('updated')} :: {f('short')[:60]}")
        continue
    if st in ('doing', 'study', 'design', 'code', 'unit', 'review'):
        recent = max(up or 0, last_gate.get(t, 0))
        if recent and NOW - recent > STALE_MIN * 60:
            mins = int((NOW - recent) / 60)
            out.append(f"STALE          {t} {name} state={st} no activity {mins} min :: {f('short')[:60]}")
    if st == 'merge-queue':
        pass
    elif {'study', 'design', 'code', 'unit'} <= passed.get(t, set()) and st not in merged_states:
        out.append(f"READY-TO-CLOSE {t} {name} state={st} all four loops passed")
    if st in merged_states:
        out.append(f"MOVE-TO-DONE   {t} {name} state={st}")

for p, f in done:
    t = f('id') or os.path.basename(p).split('-')[0]
    if state_of(f) not in merged_states and state_of(f) != 'merge-queue':
        out.append(f"BAD-STATE      {t} {os.path.basename(p)} in tasks/done with state={state_of(f)}")

# planned high tasks whose depends are all merged/dropped
done_ids = {f('id') or os.path.basename(p).split('-')[0] for p, f in done if state_of(f) in ('done', 'dropped')}
starters = []
for p, f in tasks:
    if state_of(f) != 'todo' or f('priority') != 'high':
        continue
    dep = [x for x in re.split(r'[,\s\[\]]+', f('depends')) if x.startswith('T')]
    if all(d in done_ids for d in dep):
        try:
            est = float(re.sub(r'[^0-9.]', '', f('estimate_h') or '0') or 0)
        except Exception:
            est = 0
        starters.append((est, f('id') or os.path.basename(p).split('-')[0], (f('short') or '')[:50], f('worktree')))
starters.sort()
for est, t, sh, wt in starters[:8]:
    out.append(f"DISPATCH       {t} est {est:g} h {sh} {'[' + wt + ']' if wt else ''}")

# Keeps the token counts of the agents, before their transcripts go (tools/pm/recorders).
try:
    import subprocess
    subprocess.run(['python3', '-I', os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../tools/pm/recorders/usage.py')], timeout=300, capture_output=True)
except Exception as e:
    print('usage.py:', e)

# The test machines: the PM service says what is wrong and what to do about it (tools/pm/DESIGN.md, 6.3). When it is away, the last lines of
# pool-watch.log and the age of the measurement stand here. It was dead for 4 hours on 2026-12-31 and nobody knew.
try:
    import json
    import urllib.request
    server = os.environ.get('COBALTITE_PM_SERVER', '127.0.0.1:8766')
    with urllib.request.urlopen(f'http://{server}/api/machines/problems', timeout=2) as answer:
        problems = [f"MACHINE        {p['number']} {p['kind']}: {p['words']} -> {p['action']}" for p in json.load(answer)['problems']]
    out += problems
except Exception as e:
    out.append(f"MACHINE        the PM service does not answer ({e}): systemctl --user restart pm-server")
    pool = os.environ.get('COBALTITE_HOME', os.path.expanduser('~/.cobaltite'))
    try:
        old = time.time() - os.path.getmtime(f'{pool}/pool-load.tsv')
    except OSError:
        old = 1e9
    if old > 300:
        out.append(f"NO-LOAD        pool-load.tsv is {old / 60:.0f} min old: systemctl --user restart pm-pool-report")
    try:
        lines = open(f'{pool}/logs/pool-watch.log', errors='replace').read().splitlines()[-6:]
    except OSError:
        lines = []
    out += [f"POOL           {l}" for l in lines]

print(f"wake {time.strftime('%Y-%m-%d %H:%M')}: {len(out)} lines (stale after {STALE_MIN} min)")
for line in out:
    print(line)
