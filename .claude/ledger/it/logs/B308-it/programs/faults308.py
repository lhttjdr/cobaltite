"""Plants faults and looks whether go.sh ends with 1 for each: usage, in the worktree after a good go.sh: python3 -B it308/faults308.py
Each fault is a program in place of cobaltite, cobaltite-lsp or cargo which calls the real one and changes one thing; the sound run has to end with 0."""
import os, re, shutil, stat, subprocess, sys, tempfile
T = os.path.abspath(os.environ.get('CARGO_TARGET_DIR', 'target')); REAL, LSP = T + '/debug/cobaltite', T + '/debug/cobaltite-lsp'
sys.stdout.reconfigure(line_buffering=True)
W = tempfile.mkdtemp(prefix='faults308-')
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
    if copy:  # it308 with one file changed, for this run alone
        old = open('it308/' + copy[0]).read(); assert copy[1] in old; open('it308/' + copy[0], 'w').write(old.replace(copy[1], copy[2], 1))
    try: p = subprocess.run(['bash', 'it308/go.sh', *ids.split()], env=e, capture_output=True, text=True)
    finally:
        if copy: open('it308/' + copy[0], 'w').write(old)
    return p.returncode, p.stdout + p.stderr
wrong = 0
def fault(point, what, ids, must, no=None, **k):
    """must: a text which the output has to have; no: one which it may not have."""
    global wrong
    code, out = go(ids, **k); good = code == 1 and must in out and not (no and no in out); wrong += not good
    print(f"{'RED   ' if good else 'MISSED'} ({point}) {what}: go.sh {ids} ends with {code}")
    for l in [l for l in out.split('\n') if must in l or l.startswith(('GO:', 'FAULT', 'TOTAL', 'DIFF', 'COV TOTAL')) or 'DIFF' in l][:7]: print('        ' + l[:260])
ALL = '343 348 361 371 372'
code, out = go(ALL); print(f"{'SOUND ' if code == 0 else 'MISSED'} without a fault: go.sh {ALL} ends with {code}"); wrong += code != 0
print('\n'.join('        ' + l[:260] for l in out.split('\n') if code or l.startswith(('TOTAL', 'GO', 'COV TOTAL', 'LSP'))))
B = lambda p: dict(IT_BIN=p)
tool('cargo/cargo', '#!/bin/sh\necho "error: could not compile cobaltite-ir (planted)" >&2\nexit 101\n')
fault(1, 'the build fails, an older cobaltite is there', '343', 'GO: the build failed, nothing was run', no='EQUAL', path=W + '/cargo')
fault(2, 'another output', '343', "output 'ENE", env=B(wrap('out', "if a[0] == 'run': out = out.replace(b'END', b'ENE')")))
fault(2, 'an id which is not there', '999', 'FAULT 999: no such case')
fault(2, 'an id which is not there beside a good one', '343 999', 'FAULT 999: no such case')
fault(2, 'a way is lost', '343', 'FAULT 343: 15 ways, expected 16', copy=('cases308.py', "ways='rcJKkLG', K=ok(), k=fil(*L343)", "ways='rcJKkL', K=ok(), k=fil(*L343)"))
fault(2, 'a case is lost', '344', 'FAULT 344: 4 ways, expected 8', copy=('cases308.py', "case('344-plain'", "if 0: case('344-plain'"))
fault(2, 'WITH= asks for a case of T1125', '380', 'FAULT 380: no such case', env=dict(WITH=''))
fault('2, 370', 'another run gets 62 for 61', '370', 'RUNS 370: DIFF', env=B(tool('sixty', f'''#!/bin/bash
# a run which holds the file needs its input and output as they are; only T1 and T2 are changed
if [ "$1" = run ] && [[ "${{!#}}" == */T[12].cbl ]]; then o=$({REAL} "$@"); c=$?; [ "$o" = 61 ] && o=62; echo "$o"; exit $c; fi
exec {REAL} "$@"
''')))
fault('2, 372', 'the editor tells the remark with other words', '372', 'LSP 372: DIFF', env=dict(IT_LSP=tool('lsp', f'''#!/usr/bin/env python3
import os, subprocess, sys
p = subprocess.Popen(['{LSP}'], stdin=sys.stdin, stdout=subprocess.PIPE)
while True:
    n = 0
    while (l := p.stdout.readline().strip()): n = int(l.split(b':')[1]) if l.lower().startswith(b'content-length:') else n
    if not n: break
    b = p.stdout.read(n).replace(b'without ADVANCING, while', b'without ADVANCINX, while')
    sys.stdout.buffer.write(b'Content-Length: %d\\r\\n\\r\\n' % len(b) + b); sys.stdout.flush()
''')))
fault(3, 'the formatter ruins the file', '343', 'OTHER TEXT', env=B(wrap('ruin', "if a[0] == 'format' and '--check' not in a: open(a[-1], 'w').write('RUINED\\n')")))
fault(3, 'the formatter does nothing', '361', 'OTHER TEXT', env=B(tool('idle', f'#!/bin/sh\n[ "$1" = format ] && exit 0\nexec {REAL} "$@"\n')))
fault(3, 'the formatter changes what the program does: a debugging line becomes a comment', '343', 'file f.dat', env=B(wrap('dless', "if a[0] == 'format' and '--check' not in a: t = open(a[-1]).read(); open(a[-1], 'w').write(t.replace('      D    WRITE', '           WRITE').replace('      D        MOVE   \"BB\"', '      *        MOVE   \"BB\"'))")))
fault(4, 'run writes no run.json', '371', 'DIFF no run.json', env=B(wrap('nojson', "if a[0] == 'run' and os.path.exists('run.json'): os.remove('run.json')")))
fault(4, 'java writes no class', '371', 'no class', env=B(wrap('noclass', "if a[0] == 'java': code = 1")))
fault(4, 'coverage of Java tells 0 places', '371', 'told 0 of', env=B(wrap('empty', "if a[0] == 'coverage':\n    j = json.load(open('java.json')); [p.update(procedures=[], statements=[], branches=[]) for p in j['programs']]; json.dump(j, open('java.json', 'w'))")))
fault(4, 'coverage of Java tells no executed place', '371', 'executed 0', env=B(wrap('zero', "if a[0] == 'coverage':\n    j = json.load(open('java.json'))\n    for p in j['programs']:\n        for k in ('procedures', 'statements', 'branches'):\n            for e in p[k]: e['count'] = 0\n    json.dump(j, open('java.json', 'w'))")))
fault(5, 'a stop of the run ends with 1 for 3', '348', 'exit 1, expected 3', env=B(wrap('one', "if a[0] == 'run' and code == 3: code = 1")))
fault(5, 'a refusal before the run ends with 3 for 1', '361', 'exit 3, expected 1', env=B(wrap('three', "if a[0] == 'java' and code == 1: code = 3")))
fault(5, 'a warning beside a good run', '343', 'told besides on the standard error: warning: planted', env=B(wrap('warn', "if a[0] == 'run': err += b'warning: planted\\n'")))
fault(5, 'a second message beside the stop', '348', 'told besides on the standard error: note: planted', env=B(wrap('note', "if a[0] == 'run' and code == 3: err += b'note: planted\\n'")))
fault(5, 'lint of 361-debug ends with 2 and reads nothing', '361', 'exit 2, expected 0', env=B(wrap('lint2', "if a[0] == 'lint': code, out, err = 2, b'', b'cannot read M.cbl\\n'")))
shutil.rmtree(W); print(f"FAULTS: {'all red' if not wrong else str(wrong) + ' MISSED'}"); sys.exit(1 if wrong else 0)
