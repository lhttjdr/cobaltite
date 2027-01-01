"""Plants faults and looks whether go.sh ends with 1 for each: usage, in the worktree after go.sh: python3 -B it309/faults309.py
With WITH=T1268,T1150 in a tree which has both: the faults of 402 to 405, which need them, in place of those of the certain ones; with T1277 and T1316 too: those of part 2.
Each fault is a program in place of cobaltite or cargo which calls the real one and changes one thing; the sound run has to end with 0."""
import os, re, shutil, stat, subprocess, sys, tempfile
T = os.path.abspath(os.environ.get('CARGO_TARGET_DIR', 'target')); REAL = T + '/debug/cobaltite'
sys.stdout.reconfigure(line_buffering=True)
W = tempfile.mkdtemp(prefix='faults309-')
def tool(name, text):
    p = f'{W}/{name}'; os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'w').write(text); os.chmod(p, 0o755); return p
def wrap(name, change):  # change: what is done with r (the CompletedProcess, bytes) and a (the arguments)
    return tool(name, f'''#!/usr/bin/env python3
import json, os, re, subprocess, sys
a = sys.argv[1:]; r = subprocess.run(['{REAL}', *a], stdin=sys.stdin, capture_output=True); code, out, err = r.returncode, r.stdout, r.stderr
{change}
sys.stdout.buffer.write(out); sys.stdout.flush(); sys.stderr.buffer.write(err); sys.exit(code)
''')
def go(ids, env=None, path=None, copy=None):
    e = dict(os.environ, **(env or {}))
    if path: e['PATH'] = path + ':' + e['PATH']
    if copy:  # it309 with one file changed, for this run alone
        old = open('it309/' + copy[0]).read(); assert copy[1] in old; open('it309/' + copy[0], 'w').write(old.replace(copy[1], copy[2], 1))
    try: p = subprocess.run(['bash', 'it309/go.sh', *ids.split()], env=e, capture_output=True, text=True)
    finally:
        if copy: open('it309/' + copy[0], 'w').write(old)
    return p.returncode, p.stdout + p.stderr
wrong = 0
def fault(point, what, ids, must, no=None, **k):
    """must: a text which the output has to have; no: one which it may not have."""
    global wrong
    code, out = go(ids, **k); good = code == 1 and must in out and not (no and no in out); wrong += not good
    print(f"{'RED   ' if good else 'MISSED'} ({point}) {what}: go.sh {ids} ends with {code}")
    for l in [l for l in out.split('\n') if must in l or l.startswith(('GO:', 'FAULT', 'TOTAL', 'DIFF', 'COV TOTAL')) or 'DIFF' in l][:7]: print('        ' + l[:260])
B = lambda p: dict(IT_BIN=p)
def sound(ids):
    global wrong
    code, out = go(ids); print(f"{'SOUND ' if code == 0 else 'MISSED'} without a fault: go.sh {ids} ends with {code}"); wrong += code != 0
    print('\n'.join('        ' + l[:260] for l in out.split('\n') if code or l.startswith(('TOTAL', 'GO'))))
def graph(name, change):  # change: what is done with g, the lines of the graph as they are read, v is one of them
    return wrap(name, "p = 'out/graph.ndjson'\nif a[0] == 'analyze' and os.path.exists(p):\n    g = [json.loads(l) for l in open(p)]\n" + ''.join('    ' + l + '\n' for l in change.split('\n')) + "    open(p, 'w').writelines(json.dumps(v) + '\\n' for v in g)")
def with_tasks():
    sound('402 403 404 405')
    fault('uses', 'the graph does not tell length:A', '402', "expected ['length:A', 'write:N']", env=B(graph('nolen', "g = [v for v in g if not (v.get('label') == 'USES' and v['properties'].get('access') == 'length')]")))
    fault('uses', 'the graph tells read for length', '402', "'read:A'", env=B(graph('read', "[v['properties'].update(access='read') for v in g if v.get('label') == 'USES' and v['properties'].get('access') == 'length']")))
    fault('form', 'the graph does not say form', '404', "expected ['form']", env=B(graph('noform', "[v['properties'].pop('unknown', None) for v in g if v.get('labels') == ['Statement']]")))
    fault('form', 'the graph says another word beside form', '404', "expected ['form']", env=B(graph('more', "[v['properties']['unknown'].append('user-function') for v in g if v.get('labels') == ['Statement'] and v['properties'].get('unknown')]")))
    fault('old base', 'a base of format 28 is taken and a layer is written', '403', 'told, but should not be: GRAPH WRITTEN', env=B(wrap('takes', "if '--base' in a: code, err = 0, b''; os.makedirs('two', exist_ok=True); open('two/upsert.jsonl', 'w').close()")))
    fault('old base', 'the refusal ends with 0', '403', 'exit 0, expected 3', env=B(wrap('zero3', "if '--base' in a: code = 0")))
    fault('edges', 'a CALLS too many, to the name in other letters', '405-graph', "'M//#5 > SUB'", env=B(graph('edge', "e = json.loads(json.dumps(next(v for v in g if v.get('label') == 'CALLS' and v['start']['id'].endswith('#3'))))\ne['start']['id'] = e['start']['id'].replace('#3', '#5'); g.append(e)")))
    fault('edges', 'a CALLS is lost', '405-graph', 'CALLS [', env=B(graph('lost', "g.remove(next(v for v in g if v.get('label') == 'CALLS'))")))
    J = lambda name, old, new: B(wrap(name, f"if a[0] == 'java': assert {old!r} in err or code; err = err.replace({old!r}, {new!r})"))
    fault('notes', '! for ?: the program which is not given is told as always there', '405-level', 'notes [', env=J('q', b'CALL of SUB, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it', b'what to do if SUB cannot be called is left out, as it is always there'))
    fault('notes', '~ is lost', '405-level', 'notes [', env=B(wrap('nocancel', "if a[0] == 'java': err = b''.join(l for l in err.splitlines(True) if b'note: CANCEL of' not in l)")))
    fault('notes', 'the letters of a name in a note', '405-level', 'notes [', env=J('big', b'if sub cannot', b'if SUB cannot'))
def part_two():  # WITH has T1316 and T1277 too
    sound('407 430 431 432 433 434 435 436')
    fault('T1316', 'copy names no statement', '431', 'copy of MOVE A: lines', env=B(graph('nocopy', "[v['properties'].update(copy=[]) for v in g if v.get('labels') == ['Statement']]")))
    fault('T1316', 'copy of the second INCLUDE is that of the first', '431', 'copy of SET L TO: lines', env=B(graph('samecopy', "s = [v for v in g if v.get('labels') == ['Statement'] and v['properties'].get('copy')]\n[v['properties'].update(copy=s[0]['properties']['copy']) for v in s]")))
    fault('T1316', 'the second text has no USES', '431', "uses of SET L TO in ", env=B(graph('nouses', "s = [v['id'] for v in g if v.get('labels') == ['Statement'] and 'SET L TO' in v['properties'].get('text', '')][1]\ng = [v for v in g if not (v.get('label') == 'USES' and v['start']['id'] == s)]")))
    fault('T1277', 'another refusal at the same place', '432', 'not told: GETIT.cpy:1:40: A-TXT OF A', env=B(wrap('other', "err = err.replace(b'A-TXT OF A cannot be a host variable', b'not supported: A')")))
    fault('T1316', 'copy of an error of check is empty', '430', 'copy of the errors: lines', env=B(wrap('checkcopy', "if a[:2] == ['check', '--json']:\n    j = json.loads(out); [d['position'].update(copy=[]) for d in j['diagnostics']]; out = json.dumps(j).encode()")))
    fault('T1178', 'the mistake is told for each INCLUDE', '430', 'told 2 times', env=B(wrap('each', "if a[0] == 'check' and '--json' not in a and b'problem: not understood' in out: out += out")))
    fault('T1316', 'the second WHEN takes the wrong branch', '436', 'W IS A\\nV IS A', env=B(wrap('branch', "if a[0] == 'run': out = out.replace(b'W IS A\\n', b'W IS A\\nV IS A\\n')")))
    fault('T1316', 'Java refuses the text which is copied in twice', '434', 'exit 1, expected 0', env=B(wrap('twoat', "if a[0] == 'java': code, err = 1, b'two statements at the same place of the source'")))
    fault('T1277', '11.2 takes the item with JUSTIFIED', '407', 'exit 0, expected 1', env=B(wrap('takes112', "if a[0] == 'run' and code == 1: code, err, out = 0, b'', b'[AB   ]0002\\n'")))
    fault('T1156', 'the second text has the sender of the first', '434', "output '2\\n2", env=B(wrap('held', "if a[0] == 'run': out = out.replace(b'3', b'2')")))
def certain():
    global wrong
    sound('387 388 390 391 392 397 398 400 401 437')
    tool('cargo/cargo', '#!/bin/sh\necho "error: could not compile cobaltite-ir (planted)" >&2\nexit 101\n')
    fault('build', 'the build fails, an older cobaltite is there', '387', 'GO: the build failed, nothing was run', no='EQUAL', path=W + '/cargo')
    fault('ids', 'an id which is not there beside a good one', '388 999', 'FAULT 999: no such case')
    fault('ids', 'a case of T1268 without WITH', '402', 'FAULT 402: no such case')
    fault('ways', 'a way is lost', '388', 'FAULT 388: 9 ways, expected 10', copy=('cases309.py', "exp=ok('BUSY 9065\\n', absent=['rel.dat ']), ways='rcJ')", "exp=ok('BUSY 9065\\n', absent=['rel.dat ']), ways='rc')"))
    fault('ways', 'only some ways are asked', '388', 'FAULT IT_WAYS is set', env=dict(IT_WAYS='rJ'))
    fault('guide', 'an example is not on the page any more', '397', 'FAULT guide move-subscripts.md', copy=('cases309.py', "'PROGRAM-ID. STT.'", "'PROGRAM-ID. STX.'"))
    # each fault below is what one of the four tasks took away: the old result comes back in one place
    fault('T1276', 'x"00" behind the record in the file', '387', 'file o.dat', env=B(wrap('zero', "if a[0] == 'run' and os.path.exists('o.dat'): t = open('o.dat', 'rb').read(); open('o.dat', 'wb').write(t.replace(b'  ', bytes(2)))")))
    fault('T1318', 'a file with the space beside the right one', '387', 'file o.dat  was made', env=B(wrap('space', "if a[0] == 'run': open('o.dat ', 'w').write('AB12')")))
    fault('T1156', 'the later receivers get the new value', '397', "output '2", env=B(wrap('two', "if a[0] == 'run': out = out.replace(b'3', b'2')")))
    fault('T1156', 'IBM finds a later pointer at its turn', '437', 'exit 3, expected 0', env=B(wrap('turn', "if a[0] == 'run' and b'1 null' in out: out, code, err = b'in\\n', 3, b'TN is used, but READ left it undefined\\n'")))
    fault('T1156', 'the stop of URR061 is only a warning', '398', 'exit 0, expected 3', env=B(wrap('soft', "if a[0] == 'run' and code == 3: code, out = 0, out + b'ABCDEFGH\\n'")))
    fault('T1178', 'check ends with 0 beside the mistake', '390', 'exit 0, expected 1', env=B(wrap('nil', "if a[0] == 'check': code = 0")))
    fault('T1178', 'the mistake is told as uncertain', '390', 'not told: TAIL.cpy:1:22: problem', env=B(wrap('unsure', "if a[0] == 'check': out = out.replace(b'problem: ', b'uncertain: ')")))
    fault('T1178', 'the message twice', '401', 'told 2 times', env=B(wrap('twice', "if a[0] == 'check' and b'problem: not understood' in out: out += out")))
    fault('graph', 'the graph with --base is without a node', '391', 'not told: SAME AS WHOLE', env=B(wrap('less', "p = a[a.index('-o') + 1] + '/upsert.jsonl' if '--base' in a else ''\nif p: l = open(p).readlines(); open(p, 'w').writelines(l[1:])")))
    fault('codes', 'a stop of the run ends with 1 for 3', '389', 'exit 1, expected 3', env=B(wrap('one', "if a[0] == 'run' and code == 3: code = 1")))
    fault('stderr', 'a warning beside a good run', '387', 'told besides on the standard error: warning: planted', env=B(wrap('warn', "if a[0] == 'run': err += b'warning: planted\\n'")))
    fault('stderr', 'a second message beside the stop', '389', 'told besides on the standard error: note: planted', env=B(wrap('note', "if a[0] == 'run' and code == 3: err += b'note: planted\\n'")))
W3 = os.environ.get('WITH', ''); part_two() if 'T1316' in W3 else with_tasks() if W3 else certain()
shutil.rmtree(W); print(f"FAULTS: {'all red' if not wrong else str(wrong) + ' MISSED'}"); sys.exit(1 if wrong else 0)
