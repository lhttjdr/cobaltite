"""Plants faults and looks whether go.sh ends with 1 for each: usage, in the worktree after go.sh: python3 -B it310/faults310.py
Without WITH: those of the certain members; with WITH=T1331,T1369,T1306: those of these.
Each fault is a program in place of cobaltite or cargo which calls the real one and changes one thing; the sound run has to end with 0.
The faults of the runner itself (a build which fails, a lost way, ids, pages) are those of faults309.py, whose judgements are unchanged."""
import os, re, shutil, stat, subprocess, sys, tempfile
T = os.path.abspath(os.environ.get('CARGO_TARGET_DIR', 'target')); REAL = T + '/debug/cobaltite'
sys.stdout.reconfigure(line_buffering=True)
W = tempfile.mkdtemp(prefix='faults310-')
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
        old = open('it310/' + copy[0]).read(); assert copy[1] in old; open('it310/' + copy[0], 'w').write(old.replace(copy[1], copy[2], 1))
    try: p = subprocess.run(['bash', 'it310/go.sh', *ids.split()], env=e, capture_output=True, text=True)
    finally:
        if copy: open('it310/' + copy[0], 'w').write(old)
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

RUN = lambda name, text: B(wrap(name, f"if a[0] == 'run':\n    " + text))
JAVA = lambda name, text: B(wrap(name, f"if a[0] == 'java':\n    " + text))
def certain():
    sound('409 412 413 414 415 421 438 440 442 444 445 446 452 459')
    tool('cargo/cargo', '#!/bin/sh\necho "error: could not compile cobaltite-ir (planted)" >&2\nexit 101\n')
    fault('build', 'the build fails, an older cobaltite is there', '438', 'GO: the build failed, nothing was run', no='EQUAL', path=W + '/cargo')
    fault('ways', 'a new case is lost', '444', 'FAULT 444: 0 ways, expected 3', copy=('cases310.py', "case('444'", "if 0: case('444'"))
    fault('ids', 'a case of T1331 without WITH', '447', 'FAULT 447: no such case')
    fault('T1135', 'the address stays behind the CALL', '438', 'exit 0, expected 255', env=RUN('stays', "code, err, out = (0, b'', b'ABCD\\nABCD\\n') if code in (3, 255) else (code, err, out)"))
    fault('T1135', 'Java refuses the record with an address', '440', 'exit 1, expected 0', env=JAVA('refuses', "code, err = 1, b'not supported in Java: records of the LINKAGE SECTION'"))
    fault('T1265', 'the copy is called', '440', "output 'old rates", env=RUN('copy', "out = out.replace(b'new rates', b'old rates')"))
    fault('T1265', 'the graph has a CALLS to the copy too', '409', 'CALLS [', env=B(graph('both', "e = json.loads(json.dumps(next(v for v in g if v.get('label') == 'CALLS')))\ne['end']['id'] += '-OLD'; g.append(e)")))
    fault('T1385', 'AFTER takes the value of FROM again', '442', "output '223\\n223", env=RUN('again', "out = out.replace(b'226', b'223')"))
    fault('T1323', 'REPLACE goes on into the second program', '445', "output 'duty\\nduty", env=RUN('goeson', "out = out.replace(b'tax', b'duty')"))
    fault('T1323', 'the mistake of the second program is not told', '415', 'exit 0, expected 1', env=B(wrap('silent', "if a[0] == 'check': code, out = 0, b''")))
    fault('T1310', 'two objects have one file', '421', 'file two.dat', env=RUN('onefile', "os.path.exists('two.dat') and open('two.dat', 'w').close()"))
    fault('T1334', 'the number without a sign is shown', '413', 'exit 0, expected 255', env=RUN('nosign', "code, err, out = (0, b'', out + b'+012\\n') if code in (3, 255) else (code, err, out)"))
    fault('T1279', 'a missing program ends with 3', '446', 'exit 3, expected 255', env=RUN('three', "code = 3 if code == 255 else code"))
    fault('T1278', 'the CALL takes the copy', '452', "output 'old abcd", env=RUN('oldp', "out = out.replace(b'new abcd', b'old abcd')"))
    fault('T1135 x T1156', 'Java finds the second receiver before the first is moved', '459', "output 'first", env=RUN('moved', "out = out.replace(b'second', b'first')"))
    fault('T1135', 'a record without an address is not named', '459', 'not told: NODE is used', env=RUN('unnamed', "err = err.replace(b'NODE is used', b'a record is used')"))
    fault('T0702', 'the other SELECT sees the record which was refused', '412', "output '00", env=RUN('seen', "out = out.replace(b'1one', b'3new')"))
    fault('T1323 x T1316', 'REPLACE changes what INCLUDE brings into the second program', '445', "output 'duty\\nduty", env=RUN('incl', "out = out.replace(b'tax', b'duty') if 'oracle' in a else out"))
def with_tasks():
    W3 = os.environ['WITH'].replace('all', 'T1331 T1306 T1369'); T = {'447 416 417': 'T1331', '449 451 445': 'T1306', '453 454 423 424 425': 'T1369'}
    sound(' '.join(i for i, t in T.items() if t in W3) + (' 450' if 'T1306' in W3 and 'T1331' in W3 else ''))
    if 'T1331' in W3: fault('T1279', 'the rules of Windows give 255', '447', 'exit 255, expected 32', env=RUN('win', "code = 255 if code == 32 else code"))
    if 'T1331' in W3: fault('T1331', 'both branches are done', '447', "output 'unix\\nwindows", env=RUN('branches', "out = out.replace(b'unix\\n', b'unix\\nwindows\\n')"))
    if 'T1306' in W3: fault('T1306', 'the edge of an INCLUDE is lost', '449', 'COPIES [', env=B(graph('noinc', "g.remove(next(v for v in g if v.get('label') == 'COPIES' and v['properties'].get('form') == 'INCLUDE'))")))
    if 'T1306' in W3: fault('T1306', 'form is COPY for each', '449', 'COPIES [', env=B(graph('form', "[v['properties'].update(form='COPY') for v in g if v.get('label') == 'COPIES']")))
    if 'T1306' in W3 and 'T1331' in W3: fault('T1306', 'the book of the other platform is not there', '450', 'COPIES [', env=B(graph('oneb', "l = [v for v in g if v.get('label') == 'COPIES']\nlen(l) > 1 and g.remove(l[-1])")))
    if 'T1369' in W3: fault('T1369 x T1309', 'check refuses the MOVE of a pointer', '453', 'told, but should not be: problem: ', env=B(wrap('table', "if a[0] == 'check' and '--json' not in a and code == 0: code, out = 1, b'M.cbl:12:12: problem: P1 is a pointer, so it cannot be moved to P3\\n'")))
    if 'T1369' in W3: fault('T1369', 'the value has the picture of the copy', '454', "output 'new 12", env=RUN('pic', "out = out.replace(b'00012', b'12')"))
with_tasks() if os.environ.get('WITH') else certain()
shutil.rmtree(W); print(f"FAULTS: {'all red' if not wrong else str(wrong) + ' MISSED'}"); sys.exit(1 if wrong else 0)
