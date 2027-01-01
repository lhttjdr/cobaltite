#!/usr/bin/env python3
"""The loops of a task: study, design, code, unit; then those of its batch: itdesign, it. Each ends only by a pass of its review.
Rule: README "Stages".

gate.py submit <T####> <study|design|code|unit> <who> "<what: file, patch, commit, counts>"   work handed to its review
gate.py pass   <T####> <study|design|code|unit> <who> "<what was read>"                       review passed
gate.py return <T####> <study|design|code|unit> <who> "<reason>" [study|design|code]   returned; for unit: where the fault is; for design: study, if that was wrong
gate.py submit|pass <B###> <itdesign|it> <who> "<...>"      integration test of a batch: its cases, then its result
gate.py return <B###> itdesign <who> "<reason>"
gate.py return <B###> it <who> "<reason>" "T0001:code T0002:design join"    each task named goes back there; join: the merge itself is wrong
         (submit unit: a change of the operations or of the analysis needs selfcheck/T####-logs/speed.log, by tools/dev/speed.sh; a row above its
         bound only with the reason in the text, "speed: ...")
gate.py proof <T####> <design|code>      what is missing in selfcheck/T####-<loop>.tsv, which a hand-over of design or code needs
gate.py json               the same for web/, the live board
gate.py list [batch]      stage of each task in work, and what the PM has to do next
gate.py check <batch>     exit 1 when a task of the batch has not passed all its loops
gate.py push <batch>      exit 1 when the integration test of the batch has not passed either
"""
import subprocess, glob, os, re, sys, time
os.chdir(os.path.dirname(os.path.abspath(__file__)))
GATES = ['study', 'design', 'code', 'unit']; LOG = 'gates.tsv'
STUDY_SINCE = '2026-12-29 23:36'   # a task whose design was begun earlier has no study
BEGUN = {'T1125', 'T1127'}           # begun before that, not submitted yet

def tasks():
    for f in sorted(glob.glob('tasks/T*.md')):
        s = open(f, encoding='utf8').read()
        g = lambda k: (re.search(rf'^{k}:[ \t]*(.*)$', s, re.M) or ['', ''])[1].strip()
        yield g('id'), g('state'), g('batch'), g('short') or g('title')[:50]

def events():
    if not os.path.exists(LOG): return []
    return [l.rstrip('\n').split('\t') for l in open(LOG, encoding='utf8') if l[:2] == '20']

def status(task, ev):
    """Of each gate: open, submitted, passed or returned; the number of returns; who submitted last."""
    # No study: a design begun before the rule, or a small task.
    if task in BEGUN or any(e[1] == task and e[3] == 'design' and e[2] == 'submit' and (e[0] < STUDY_SINCE or e[5].startswith('small:')) for e in ev): first = 'passed'
    else: first = 'open'
    st = {g: 'open' for g in GATES}; st['study'] = first; back = dict.fromkeys(GATES, 0); by = dict.fromkeys(GATES, '')
    for _, t, verb, gate, who, what, *to in ev:
        if t != task: continue
        at = GATES.index(gate)
        if verb == 'submit':
            st[gate] = 'submitted'; by[gate] = who
            for g in GATES[at + 1:]: st[g] = 'open'        # what follows rests on what is now changed
        elif verb == 'pass': st[gate] = 'passed'
        else:
            back[gate] += 1; st[gate] = 'returned'
            if to and to[0] in GATES[:at]:
                st[to[0]] = 'returned'
                for g in GATES[GATES.index(to[0]) + 1:]: st[g] = 'open'
    return st, back, by

# The self-check of the author (user, 2026-12-30: passed at the first review, by better work and not by a lower bar).
KINDS = {
    'reader': 'every place that answers the same question or reads the same value (semantics, ir, interp, llvm and native, java, check, lint, graph, formatter), with the search that found it',
    'valid': 'a valid program that looks like a refused one, or runs on main today, tried: the log',
    'refusal': 'each refusal: page, place, words, and its remedy tried as the message says it: the log; or "none"',
    'claim': 'each sentence about what the code or a program does: file:line or log',
    'when': 'the conditions of each rule: dialects, versions, directives, Pro*COBOL, platform, and what holds without them',
    'told': 'every guide page, compatibility row, case row and message that tells the state before the change (search the statement and "not yet", "once" in docs/using and design/cases), each corrected or still true; or "none: no behaviour changed"',
    'control': 'each condition of a new or changed rule, dropped alone: the test that turns red, and the program just outside of the condition; or "none: no rule changed"',
    'question': 'a question of cases.md that applies, and the row that answers it',
}
PROVED = {'reader', 'valid', 'claim'}

def proof(task, gate, returns):
    """What is missing in the self-check: lines `kind<TAB>what<TAB>evidence`."""
    points = f'selfcheck/{task}-points.md'
    P = re.findall(r'^(P\d+)\b', open(points, encoding='utf8').read(), re.M) if os.path.exists(points) else []
    if not P: return [f'{points} is missing: the reviewer writes the points of the review BEFORE the work begins (lines "P1 ..."); ask the PM']
    f = f'selfcheck/{task}-{gate}.tsv'
    if gate == 'design' and not os.path.exists(f) and os.path.exists(f'selfcheck/{task}-code.tsv'): f = f'selfcheck/{task}-code.tsv'    # a small task has one proof for both
    if not os.path.exists(f): return [f'{f} is missing (kinds: {", ".join(KINDS)}; see task-work, "Self-check with proof")']
    lines = open(f, encoding='utf8').readlines()
    also = f'selfcheck/{task}-code.tsv'        # a design changed while it was coded: the proof of the code counts for it too
    if gate == 'design' and f != also and os.path.exists(also): lines += open(also, encoding='utf8').readlines()
    rows = [l.rstrip('\n').split('\t') for l in lines if l.strip() and l[0] != '#']; bad = []
    for r in rows:
        if len(r) < 3 or not r[1].strip() or not r[2].strip(): bad.append('no evidence: ' + ' '.join(r)[:80]); continue
        if r[0] in PROVED:
            at = [re.sub(r':\d+(-\d+)?$', '', p.strip('`,;()')) for p in r[2].split() if '/' in p]
            here = [p for p in at if any(os.path.exists(os.path.join(b, os.path.expanduser(p))) for b in ('', '../..', *glob.glob('../../../koopa-rs-*')))]
            if not here and not r[2].startswith('none'): bad.append(f'{r[0]}: names no file or log that exists: {r[1][:60]}')
    # A log of the tests which is red, or older than the code it stands for, proves nothing (T1170). Logs of controls are red by their nature.
    head = open(glob.glob(f'tasks/{task}*.md')[0], encoding='utf8').read() if glob.glob(f'tasks/{task}*.md') else ''
    branch = re.search(r'^branch: *(\S+)', head, re.M)
    at = subprocess.run(['git', 'log', '-1', '--no-merges', '--format=%ct', branch.group(1), '--', '../../crates', '../../apps'], capture_output=True, text=True).stdout.strip() if branch else ''
    logs = [p for n in ('tests', 'suites', 'unit', 'precheck') for p in glob.glob(f'selfcheck/{task}-logs/{n}.log')]
    for p in logs:         # a test which is red and green later in the same log counts as green
        last = dict(re.findall(r'^\s*test (\S+) .*?(ok|FAILED)$', open(p, encoding='utf8', errors='replace').read(), re.M))
        red = [n for n, r in last.items() if r == 'FAILED']
        if red: bad.append(f'{p} has a red test ({red[0]}): run it again on the commit, or name the log otherwise if it is of a control')
    shared = branch and sum(re.search(rf'^branch: *{re.escape(branch.group(1))}\s*$', open(p, encoding='utf8').read(), re.M) is not None for p in glob.glob('tasks/T*.md')) > 1
    if at and logs and not shared and max(os.path.getmtime(p) for p in logs) < int(at): bad.append(f'the logs of selfcheck/{task}-logs are older than the last commit of code in {branch.group(1)}: run the tests on the commit')
    told = {p for r in rows if len(r) > 2 and r[2].strip() for p in re.findall(r'\bP\d+\b', r[1])}
    bad += [f'point {p} of {points} has no line which answers it (name it in the second column)' for p in P if p not in told]
    bad += [f'no line of kind {k}: {w}' for k, w in KINDS.items() if not any(r[0] == k for r in rows)]
    # Every design has the table of all combinations (selfcheck/T####-matrix.tsv): the first line names the dimensions, each other line
    # is a combination and what answers it: row ids, or `none: <reason>`. 30 of 58 designs were returned twice or more for a cell
    # which nobody had looked at (2026-12-30). Not for designs handed over before.
    # Nor for the tasks of batch 302, whose code was written and reviewed before the rule.
    if gate == 'design' and task not in ('T1160',) and not any(e[1] == task and e[3] == 'design' and e[2] == 'submit' and e[0] < '2026-12-30 14:30' for e in events()):
        m = f'selfcheck/{task}-matrix.tsv'
        cells = [l.rstrip('\n').split('\t') for l in open(m, encoding='utf8') if l.strip()][1:] if os.path.exists(m) else []
        if len(cells) < 4: bad.append(f'{m} is missing: all combinations (what x where to x size x dialect x way), each with its row ids or `none: <reason>` in the last column')
        bad += [f'{m}: nothing answers {" / ".join(c[:-1])[:90]}' for c in cells if not c[-1].strip() or c[-1].strip() in ('none', 'none:', '?')][:12]
    if returns > 1 and sum(r[0] == 'cause' for r in rows) < returns - 1:
        bad.append(f'{returns} returns: a line `cause` for each from the second on: the common cause, found with the PM, and the search that shows no other place has it')
    return bad

def speed_open(task, what):
    """Why the unit test of a task is not handed over for its speed: a change of the operations or of the analysis needs selfcheck/T####-logs/speed.log
    (tools/dev/speed.sh, bound 2 %). A row above it is taken when `what` says why it has to be: "speed: ..."."""
    tools = os.path.abspath('../../tools/dev')
    if not os.path.exists(f'{tools}/speed.py'): return ''        # not on this main yet
    if tools not in sys.path: sys.path.append(tools)
    import speed
    head = open(glob.glob(f'tasks/{task}*.md')[0], encoding='utf8').read()
    named = re.search(r'^branch: *(\S+)', head, re.M)
    # Most heads name none: then the branch t#### on which the last commit is.
    own = (speed.git('for-each-ref', '--sort=-committerdate', '--format=%(refname:short)', f'refs/heads/{task.lower()}', f'refs/heads/{task.lower()}-*') or '').split()
    branch = named.group(1) if named else own[0] if own else ''
    if not branch: return ''
    base, files = speed.needed(branch)
    why = speed.log_says(f'selfcheck/{task}-logs/speed.log', branch) if files else None
    if not why or ': over the ' in why and re.search(r'\bspeed: *\S', what): return ''
    return f'{why}\n  {files[0]}{f" and {len(files) - 1} more" if files[1:] else ""} of {branch} can make check or a program slower: tools/dev/speed.sh <worktree> ({base[:10]} is its base)' + ('; or say in the hand-in why it has to be so: "speed: ..."' if ': over the ' in why else '')

def record(verb, task, gate, who, what, to=''):
    ev = events(); st, back, by = status(task, ev); at = GATES.index(gate)
    if task not in {t[0] for t in tasks()}: sys.exit(f'no open task {task}')
    for g in GATES[:at]:
        if g == 'study' and gate == 'design' and what.startswith('small:'): continue
        if st[g] != 'passed': sys.exit(f'{task}: {gate} cannot be {verb}ed, {g} is {st[g]}')
    if verb == 'submit' and gate in ('design', 'code'):
        # Not for tasks whose code had been handed over before the rule.
        old = any(e[1] == task and e[3] == 'code' and e[2] == 'submit' and e[0] < '2026-12-30 04:15' for e in ev)
        bad = [] if old else proof(task, gate, back[gate])
        if bad: sys.exit(f'{task}: not handed over, the self-check is not whole:\n  ' + '\n  '.join(bad))
    if verb == 'submit' and gate == 'unit' and (bad := speed_open(task, what)): sys.exit(f'{task}: not handed over: {bad}')
    if verb == 'pass' and gate == 'study' and not os.path.exists(f'selfcheck/{task}-points.md'):
        sys.exit(f'{task}: the checker of the study writes selfcheck/{task}-points.md first: what the reviews of design and code will ask')
    if verb != 'submit':
        # Who codes can send a passed design back (T1187, T1226: a rule which its own rows refute).
        if st[gate] != 'submitted' and (verb, gate, st[gate]) != ('return', 'design', 'passed'): sys.exit(f'{task}: {gate} was not submitted (it is {st[gate]})')
        if who == by[gate]: sys.exit(f'{task}: the author cannot review the own work')
        if verb == 'pass' and who == 'pm': sys.exit('the PM passes nothing: a reviewer does')
    # Separate roles: the designer does not code, the reviewer of the design does not review the code.
    def of(v, g): return {e[4] for e in ev if e[1] == task and e[3] == g and e[2] in v}
    # Who wrote the design up to its first pass; what the coder corrects in its words after a return is reviewed as design again.
    d = [e for e in ev if e[1] == task and e[3] == 'design']; n = next((i for i, e in enumerate(d) if e[2] == 'pass'), len(d))
    if verb == 'submit' and gate == 'code' and who in {e[4] for e in d[:n] if e[2] == 'submit'} and not what.startswith('small:'):
        sys.exit(f'{task}: the designer does not write the code (a small task: start the text with "small:")')
    # Who checked a study of somebody else may write the design (he knows it best); a third one reviews it. Only a small task may
    # have one reviewer for study and design.
    small = any(e[1] == task and e[3] == 'design' and e[2] == 'submit' and e[5].startswith('small:') for e in ev)
    if verb != 'submit' and gate == 'design' and not small and who in of(['pass', 'return'], 'study'):
        sys.exit(f'{task}: {who} checked the study; the design needs another reviewer')
    if verb != 'submit' and gate == 'code' and not small and who in of(['pass', 'return'], 'design'):
        sys.exit(f'{task}: {who} reviewed the design; the code needs another reviewer')
    if verb != 'submit' and gate == 'unit' and who in of(['submit'], 'code') | of(['submit'], 'design'):
        sys.exit(f'{task}: the results are not reviewed by an author')
    if verb == 'return' and gate == 'unit' and to not in ('design', 'code'):
        sys.exit('a return of unit names where the fault is: design or code')
    new = not os.path.exists(LOG)
    with open(LOG, 'a', encoding='utf8') as f:
        if new: f.write('time\ttask\tverb\tgate\twho\twhat\tback to\n')
        f.write('\t'.join([time.strftime('%Y-%m-%d %H:%M'), task, verb, gate, who, ' '.join(what.split()), to]) + '\n')
    n = back[gate] + (verb == 'return')
    print(task, gate, verb, f'(returns of {gate}: {n})' + (' : PM finds the cause before the next round' if verb == 'return' and n > 1 else ''))

def batch_status(b, ev):
    st = {'itdesign': 'open', 'it': 'open'}; by = dict.fromkeys(st, ''); back = dict.fromkeys(st, 0)
    for _, t, verb, gate, who, what, *to in ev:
        if t != b: continue
        st[gate] = {'submit': 'submitted', 'pass': 'passed', 'return': 'returned'}[verb]
        if verb == 'submit': by[gate] = who
        back[gate] += verb == 'return'
        if gate == 'itdesign' and verb != 'pass': st['it'] = 'open'
    # What a task changes after the integration test opens it again.
    last = max((k for k, e in enumerate(ev) if e[1] == b and e[3] == 'it' and e[2] == 'pass'), default=None)
    mine = {i for i, _, x, _ in tasks() if x == b[1:]}
    if last is not None and any(e[1] in mine and e[2] in ('submit', 'return') for e in ev[last:]): st['it'] = 'open'
    return st, by, back

def record_batch(verb, b, gate, who, what, to=''):
    ev = events(); st, by, back = batch_status(b, ev)
    if gate == 'it' and st['itdesign'] != 'passed': sys.exit(f'{b}: the cases of the integration test have not passed (itdesign is {st["itdesign"]})')
    if gate == 'it' and verb == 'submit' and listing(b[1:]): sys.exit(f'{b}: no integration test before the unit tests of all its tasks have passed')
    if verb != 'submit':
        if st[gate] != 'submitted': sys.exit(f'{b}: {gate} was not submitted (it is {st[gate]})')
        if who == by[gate] or who == 'pm': sys.exit(f'{b}: reviewed by somebody else than the author and the PM')
        if gate == 'it' and who in {e[4] for e in ev if e[2] == 'submit' and e[3] in ('code', 'design') and e[1] in {i for i, _, x, _ in tasks() if x == b[1:]}}:
            sys.exit(f'{b}: {who} wrote a part of it')
    back_to = []
    if verb == 'return' and gate == 'it':
        back_to = to.split()
        if not back_to or any(not re.fullmatch(r'T\d{4}:(design|code)|join', x) for x in back_to): sys.exit('name where each fault is: "T0001:code T0002:design join"')
    now = time.strftime('%Y-%m-%d %H:%M'); what = ' '.join(what.split())
    with open(LOG, 'a', encoding='utf8') as f:
        f.write('\t'.join([now, b, verb, gate, who, what, to]) + '\n')
        for x in back_to:
            if x != 'join': f.write('\t'.join([now, x[:5], 'return', 'unit', who, f'integration test of {b}: {what}', x[6:]]) + '\n')
    print(b, gate, verb, f'(returns of {gate}: {back[gate] + (verb == "return")})')

def listing(batch):
    ev = events(); red = 0; seen = {e[1] for e in ev}
    for i, state, b, short in tasks():
        if (batch and b != batch) or state in ('merged', 'dropped') or (state == 'planned' and i not in seen): continue
        st, back, by = status(i, ev)
        cur = next((g for g in GATES if st[g] != 'passed'), None)
        do = 'ready for the batch' if not cur else {'open': f'author: {cur}', 'returned': f'author corrects {cur}',
              'submitted': f'PM: get the {cur} reviewed'}[st[cur]]
        if cur and back[cur] > 1: do += f' ({back[cur]} returns: find the cause)'
        red += bool(cur); print(i, ' '.join(f'{g}={st[g]}' for g in GATES), '|', do, '|', short)
    print(red, 'tasks not through all loops')
    if batch: print(f'B{batch}', ' '.join(f'{g}={v}' for g, v in batch_status(f'B{batch}', ev)[0].items()))
    return red

def as_json():
    """For web/: the loops of every open task, all events, and the batches."""
    import json
    ev = [e for e in events() if len(e) >= 6]; out = {}; T = list(tasks()); on = [e for e in ev if e[3] in GATES]
    for i, state, b, _ in T:
        st, back, _ = status(i, on); out[i] = dict(gates=st, returns=back, loop=next((g for g in GATES if st[g] != 'passed'), 'batch'))
    E = [dict(task=e[1], at=int(time.mktime(time.strptime(e[0], '%Y-%m-%d %H:%M'))), verb=e[2], gate=e[3], what=e[5]) for e in ev]
    print(json.dumps(dict(tasks=out, events=E, batches={b: batch_status(f'B{b}', ev)[0] for b in {t[2] for t in T if t[2].isdigit()}}), ensure_ascii=False))

def main():
    a = sys.argv[1:]
    if not a: sys.exit(__doc__)
    if a[0] in ('submit', 'pass', 'return'):
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from switched import refuse
        refuse(f'pm {a[0]}')
    if a[0] == 'json': as_json()
    elif a[0] == 'proof' and len(a) == 3 and a[2] in ('design', 'code'):
        bad = proof(a[1], a[2], status(a[1], events())[1][a[2]]); print('\n'.join(bad) or 'whole'); sys.exit(bool(bad))
    elif a[0] == 'list': listing(a[1] if len(a) > 1 else '')
    elif a[0] == 'check': sys.exit(bool(listing(a[1])))
    elif a[0] == 'push':
        bad = bool(listing(a[1])) or batch_status(f'B{a[1]}', events())[0]['it'] != 'passed'
        if not bad: print('Push now. Standing permission of the user (2027-01-01): do not ask.')
        sys.exit(bad)
    elif a[0] in ('submit', 'pass', 'return') and len(a) >= 5 and re.fullmatch(r'B\d+', a[1]) and a[2] in ('itdesign', 'it'): record_batch(*a[:5], *a[5:6])
    elif a[0] in ('submit', 'pass', 'return') and len(a) >= 5 and a[2] in GATES: record(*a[:5], *a[5:6])
    else: sys.exit(__doc__)

if __name__ == '__main__': main()
