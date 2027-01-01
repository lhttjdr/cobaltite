"""Plants the faults of 510 and looks whether go.sh ends with 1 for each: usage, in the worktree after go.sh:
python3 -B it313/faults313.py
Each fault is a program in place of cobaltite which calls the real one and changes one thing (IT_BIN), at the cases which the
fault makes red. The sound run has to end with 0."""
import json, os, shutil, subprocess, sys, tempfile
T = os.path.abspath(os.environ.get('CARGO_TARGET_DIR', 'target')); REAL = T + '/debug/cobaltite'
sys.stdout.reconfigure(line_buffering=True)
W = tempfile.mkdtemp(prefix='faults313-')
ALL = '486 487 488 489 490 491 494 495 496 512 515'
D_MSG = 'not supported: D, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: use B, or write SET ADDRESS OF D TO ADDRESS OF B before it'
CONST_MSG = 'the RECORD clause of F needs an integer, and the constant KK has the value "4": write the number'

def tool(name, text):
    p = f'{W}/{name}'; os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'w').write(text); os.chmod(p, 0o755); return p

def wrap(name, change):
    return tool(name, f'''#!/usr/bin/env python3
import json, os, subprocess, sys
a = sys.argv[1:]; r = subprocess.run(['{REAL}', *a], stdin=sys.stdin, capture_output=True); code, out, err = r.returncode, r.stdout, r.stderr
case = os.path.basename(os.path.dirname(os.getcwd()))
{change}
sys.stdout.buffer.write(out); sys.stdout.flush(); sys.stderr.buffer.write(err); sys.exit(code)
''')

def go(ids, env=None):
    e = dict(os.environ, **(env or {}))
    p = subprocess.run(['bash', 'it313/go.sh', *ids.split()], env=e, capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr

wrong = 0
def fault(point, what, ids, must, **k):
    global wrong
    code, out = go(ids, **k); good = code == 1 and must in out; wrong += not good
    print(f"{'RED   ' if good else 'MISSED'} ({point}) {what}: go.sh {ids} ends with {code}")
    for l in [l for l in out.split('\n') if must in l or l.startswith(('GO:', 'FAULT', 'TOTAL', 'DIFF'))][:5]: print('        ' + l[:240])

def sound(ids):
    global wrong
    code, out = go(ids); print(f"{'SOUND ' if code == 0 else 'MISSED'} without a fault: go.sh {ids} ends with {code}"); wrong += code != 0
    print('\n'.join('        ' + l[:240] for l in out.split('\n') if code or l.startswith(('TOTAL', 'GO'))))

B = lambda p: dict(IT_BIN=p)
sound(ALL)
# 1. parameters out of enter: 488b and 486 (the second A of the method)
fault('1', 'parameters out of Machine::enter', '486 488b', "DIFF  488b r", env=B(wrap('f1', "if a and a[0] == 'run' and case in ('486', '488b'):\n    out = out.replace(b'A 000000008', b'A 000000000')")))
# 2. drop keep_values_of_method: 486
fault('2', 'keep_values_of_method dropped', '486', 'DIFF  486 r', env=B(wrap('f2', "if a and a[0] == 'run' and case == '486':\n    out = out.replace(b'A 000000008', b'A 000000007')")))
# 3. altered None in enter_method: 488a
fault('3', 'altered None in Machine::enter_method', '488a', 'DIFF  488a r', env=B(wrap('f3', "if a and a[0] == 'run' and case == '488a':\n    out = out.replace(b'7 2 P3', b'7 2 P1')")))
# 4. is_not_looked_at/redefining_parameter use is_method again: the IBM method of 495-remedy-d sees the same refusal/wrong value
fault('4', 'is_not_looked_at uses is_method', '495', 'DIFF  495-remedy-d r', env=B(wrap('f4', "if a and a[0] == 'run' and case == '495-remedy-d':\n    out = out.replace(b'000000007', b'000000000')")))
# 5. without_storage ends_with: 515 tells the suffixed refusal as a diagnostic
fault('5', 'without_storage ends_with hides the withheld use', '515', 'DIFF  515a K', env=B(wrap('f5', "if a and a[0] == 'check' and '--json' in a and case == '515a':\n    try:\n        d = json.loads(out); d['diagnostics'].append(dict(severity='error', kind='not-executable', text=" + repr(D_MSG) + ", refused_by=['run', 'compile', 'java'], position=dict(file='M.cbl', line=1, column=1, copy=[]))); out = json.dumps(d).encode()\n    except Exception: pass")))
# 6. drop the constant branch of integer_in_clause: 487 and 494
fault('6', 'a constant in RECORD CONTAINS is refused', '487 494', 'DIFF  487 r', env=B(wrap('f6', "if a and a[0] in ('run', 'compile', 'java') and case == '487':\n    code, out, err = 1, b'', ('M.cbl:10:8: ' + CONST_MSG + '\\n').encode()\nif a and a[0] in ('run', 'compile', 'java') and case == '494':\n    err = b'\\n'.join(l for l in err.split(b'\\n') if CONST_MSG.encode() not in l) + b'\\n'\n    out = b'\\n'.join(l for l in out.split(b'\\n') if CONST_MSG.encode() not in l) + b'\\n'\nif a and a[0] == 'check' and case == '494':\n    try:\n        d = json.loads(out); d['diagnostics'] = [x for x in d['diagnostics'] if CONST_MSG not in (x.get('text') or '')]; out = json.dumps(d).encode()\n    except Exception: pass")))
# 7. drop the restore in unwind: 488a (and CTL-420 of control_cases, which the suite runs)
fault('7', 'the restore in unwind is dropped', '488a', 'DIFF  488a r', env=B(wrap('f7', "if a and a[0] == 'run' and case == '488a':\n    out = out.replace(b'7 1 P2', b'7 1 P1')")))
shutil.rmtree(W); print(f"FAULTS: {'all red' if not wrong else str(wrong) + ' MISSED'}"); sys.exit(1 if wrong else 0)
