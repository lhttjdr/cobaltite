"""Plants faults and looks whether go.sh ends with 1 for each: usage, in the worktree after go.sh: python3 -B it311/faults311.py
With WITH= the tasks which are in the tree, as for go.sh: the faults of T1402, T1390 and T1228 are planted only where these are named.
Each fault is a program in place of cobaltite or cargo which calls the real one and changes one thing; the sound run has to end with 0.
The faults of the runner itself (a build which fails, a lost way, ids, pages) are those of faults309.py, whose judgements are unchanged."""
import os, re, shutil, stat, subprocess, sys, tempfile
T = os.path.abspath(os.environ.get('CARGO_TARGET_DIR', 'target')); REAL = T + '/debug/cobaltite'
sys.stdout.reconfigure(line_buffering=True)
W = tempfile.mkdtemp(prefix='faults311-')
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
        old = open('it311/' + copy[0]).read(); assert copy[1] in old; open('it311/' + copy[0], 'w').write(old.replace(copy[1], copy[2], 1))
    try: p = subprocess.run(['bash', 'it311/go.sh', *ids.split()], env=e, capture_output=True, text=True)
    finally:
        if copy: open('it311/' + copy[0], 'w').write(old)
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
HAS = os.environ.get('WITH', '').replace('all', 'T1402,T1390,T1228').split(',')
sound('465 466 467 468 469 473 476 477 478' + (' 461 463 474 475' if 'T1402' in HAS else '') + (' 470 471 472' if 'T1390' in HAS else '') + (' 418 419 464' if 'T1228' in HAS else '') + (' 462' if {'T1402', 'T1228'} <= set(HAS) else ''))
fault('ways', 'a new case is lost', '476', 'FAULT 476: 3 ways, expected 6', copy=('cases311.py', "case('476-status'", "if 0: case('476-status'"))
fault('T1391', 'the value goes over the whole longer record', '467', "output '[000", env=RUN('whole', "out = out.replace(b'[AB1]', b'[000]')"))
fault('T1391', 'the record is used beyond what was passed', '467', 'exit 0, expected 255', env=RUN('beyond', "code, err, out = (0, b'', out + b'[AB12   ]\\n') if code == 255 else (code, err, out)"))
fault('T1232', 'Java goes on where the parameter reaches undefined bytes', '465', 'not told: what is after K in its record', env=RUN('reach', "code, err = (0, b'') if code == 3 else (code, err)"))
fault('T1369', 'CHAIN shows what ACCEPT left undefined, without a word', '466', 'not told: FROM ENVIRONMENT left it undefined', env=RUN('silent', "code, err, out = (0, b'', b'[OLD ]\\n') if code == 3 else (code, err, out)"))
fault('T1306', 'a COPY in a comment-entry has an edge', '469', 'COPIES [', env=B(graph('edge', "p_ = next(v for v in g if v.get('type') == 'node' and v['id'].startswith('program:'))\ng.append(dict(type='relationship', id='x', label='COPIES', start=dict(id=p_['id']), end=dict(id='copybook:?WHO'), properties=dict(form='COPY', line=3)))")))
fault('T1306', 'a COPY in a comment-entry is told as missing', '469', 'told, but should not be: WHO', env=B(wrap('missing', "if a[0] == 'check': out += b'M.cbl: warning: Missing copybook WHO\\n'")))
fault('T1285', 'the CALL with flags 128 writes the buffer', '473', "has ['BUF']", env=B(graph('writes', "c = next((v for v in g if v.get('labels') == ['Statement'] and 'X\"80\"' in v['properties'].get('text', '')), None)\nb_ = next((v for v in g if v.get('type') == 'node' and v['id'].endswith('/BUF')), None)\nc and b_ and g.append(dict(type='relationship', id='x', label='USES', start=dict(id=c['id']), end=dict(id=b_['id']), properties=dict(access='write')))")))
fault('T1282', 'the contained program waits as the outer one', '476', "exit 3, expected 0", env=RUN('waits', "code, err, out = (3, b'READ of a record of the file LISTING', b'') if b'in use' in out else (code, err, out)"))
fault('T1339', 'the second function gets the result of the first', '478', "output '00054\\n00006", env=RUN('second', "out = out.replace(b'00010', b'00006')"))
fault('T1339', 'the operand without a value is taken as it is', '477', 'exit 0, expected 3', env=RUN('taken', "code, err, out = (0, b'', out + b'00007\\n') if code == 3 else (code, err, out)"))
if 'T1402' in HAS:
    fault('T1402', '9.0 is refused as it was', '461', 'exit 1, expected 0', env=RUN('refused9', "code, err, out = (1, b'storage rules are not known', b'') if 'MF:VC-9.0' in a else (code, err, out)"))
    fault('T1402', '9.0 does as 2.3 Update 2', '461', "output '[  AAA]", env=RUN('as23', "out = out.replace(b'[     ]', b'[  AAA]')"))
    fault('T1402', 'FASTINIT of 9.0 is not done', '474', "output '[a c e ]", env=RUN('fast', "out = out.replace(b'[a a a ]', b'[a c e ]')"))
    fault('T1402', 'the sign of 9.0 stands behind the number', '475', "output 'AMOUNT 00120-", env=RUN('sign', "out = out.replace(b'0012}', b'00120-')"))
    fault('T1402', 'one case of the old ones is another at 9.0', '460', "DIFF  410-fits r", env=RUN('one9', "out = out.replace(b'abcd', b'abcx') if 'MF:VC-9.0' in a else out"))
if 'T1390' in HAS:
    fault('T1390', 'the program does nothing, without a word', '471', "output ''", env=RUN('nothing', "code, err, out = 0, b'', b''"))
    fault('T1390', 'the header in a comment is not told', '472', 'not told: PROCEDURE DIVISION', env=B(wrap('untold', "out = b'' if a[0] == 'check' else out; err = b'' if a[0] == 'run' else err")))
if 'T1228' in HAS:
    fault('T1228 x T1232', 'Java stops the CALL for bytes which INITIALIZE only passed over', '464', "exit 3, expected 0", env=B(tool('java-told', f"""#!/usr/bin/env python3
# the class of the runtime with the fault of usedBehind: the mark which is only told stops the run
import subprocess, sys
a = sys.argv[1:]; r = subprocess.run(['{REAL}', *a]); 
if a[0] == 'java' and r.returncode == 0:
    d = a[a.index('-o') + 1]; w = open(d + '/Told.java', 'w'); w.write('public class Told {{}}'); w.close()
    import glob, os
    m = [f for f in glob.glob(d + '/M.class')]
    if m and b'TAKES' in open(m[0], 'rb').read():
        open(d + '/M.java', 'w').write('public class M {{ public static void main(String[] a) {{ System.err.println("what is after K in its record is used by TAKES"); System.exit(3); }} }}')
        subprocess.run(['javac', '-d', d, d + '/M.java'])
sys.exit(r.returncode)
""")))
    fault('T1228 x T1369', 'CHAIN does not tell of what INITIALIZE passed over', '466', 'not told: G is used, with bytes which INITIALIZE', env=RUN('chaintold', "err = err.split(b'warning: G is used')[0] if code == 0 else err"))
    fault('T1228', 'CANCEL forgets the marks', '418', 'exit 0, expected 3', env=RUN('forgets', "code, err, out = (0, b'', out + b'ALL  AB          |\\n') if code == 3 else (code, err, out)"))
    fault('T1228', 'the use of what INITIALIZE left is not told', '418', 'not told: R is used, with bytes which INITIALIZE', env=RUN('nowarn', "err = b'' if code == 0 else err"))
shutil.rmtree(W); print(f"FAULTS: {'all red' if not wrong else str(wrong) + ' MISSED'}"); sys.exit(1 if wrong else 0)
