#!/usr/bin/env python3
"""The loops of a task: study, design, code, test. Each ends only by a pass of its review. Rule: README "Stages".

gate.py submit <task> <study|design|code|test> <who> "<what: file, patch, commit, counts>"   work handed to its review
gate.py pass   <task> <study|design|code|test> <who> "<what was read>"                       review passed
gate.py return <task> <study|design|code|test> <who> "<reason>" [study|design|code]     review returned; for test: where the fault is; for design: study, if that was wrong
gate.py list [batch]      stage of each task in work, and what the PM has to do next
gate.py check <batch>     exit 1 when a task of the batch has not passed all
"""
import glob, os, re, sys, time
os.chdir(os.path.dirname(os.path.abspath(__file__)))
GATES = ['study', 'design', 'code', 'test']; LOG = 'gates.tsv'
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

def record(verb, task, gate, who, what, to=''):
    ev = events(); st, back, by = status(task, ev); at = GATES.index(gate)
    if task not in {t[0] for t in tasks()}: sys.exit(f'no open task {task}')
    for g in GATES[:at]:
        if g == 'study' and gate == 'design' and what.startswith('small:'): continue
        if st[g] != 'passed': sys.exit(f'{task}: {gate} cannot be {verb}ed, {g} is {st[g]}')
    if verb != 'submit':
        if st[gate] != 'submitted': sys.exit(f'{task}: {gate} was not submitted (it is {st[gate]})')
        if who == by[gate]: sys.exit(f'{task}: the author cannot review the own work')
        if verb == 'pass' and who == 'pm': sys.exit('the PM passes nothing: a reviewer does')
    # Separate roles: the designer does not code, the reviewer of the design does not review the code.
    def of(v, g): return {e[4] for e in ev if e[1] == task and e[3] == g and e[2] in v}
    if verb == 'submit' and gate == 'code' and who in of(['submit'], 'design') and not what.startswith('small:'):
        sys.exit(f'{task}: the designer does not write the code (a small task: start the text with "small:")')
    if gate == 'design' and who in of(['pass', 'return'], 'study'): sys.exit(f'{task}: {who} checked the study; the design needs others')
    if verb != 'submit' and gate == 'code' and who in of(['pass', 'return'], 'design'):
        sys.exit(f'{task}: {who} reviewed the design; the code needs another reviewer')
    if verb != 'submit' and gate == 'test' and who in of(['submit'], 'code') | of(['submit'], 'design'):
        sys.exit(f'{task}: the results are not reviewed by an author')
    if verb == 'return' and gate == 'test' and to not in ('design', 'code'):
        sys.exit('a test return names where the fault is: design or code')
    new = not os.path.exists(LOG)
    with open(LOG, 'a', encoding='utf8') as f:
        if new: f.write('time\ttask\tverb\tgate\twho\twhat\tback to\n')
        f.write('\t'.join([time.strftime('%Y-%m-%d %H:%M'), task, verb, gate, who, ' '.join(what.split()), to]) + '\n')
    n = back[gate] + (verb == 'return')
    print(task, gate, verb, f'(returns of {gate}: {n})' + (' : PM finds the cause before the next round' if verb == 'return' and n > 1 else ''))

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
    print(red, 'tasks not through all loops'); return red

a = sys.argv[1:]
if not a: sys.exit(__doc__)
if a[0] == 'list': listing(a[1] if len(a) > 1 else '')
elif a[0] == 'check': sys.exit(bool(listing(a[1])))
elif a[0] in ('submit', 'pass', 'return') and len(a) >= 5 and a[2] in GATES: record(*a[:5], *a[5:6])
else: sys.exit(__doc__)
