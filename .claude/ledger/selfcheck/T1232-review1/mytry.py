"""New shapes for the rows: run and translated Java, today, on the existing binary."""
import pathlib, subprocess

B = pathlib.Path('/home/demo/.cobaltite/scratch-moved/T1232-review')
BIN = '/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
JDK = pathlib.Path('/home/demo/.local/share/mise/installs/java/temurin-17/bin')


def program(name, data, procedure, linkage=None, using=''):
    lines = ['IDENTIFICATION DIVISION.', f'PROGRAM-ID. {name}.', 'DATA DIVISION.']
    lines += data
    if linkage:
        lines += ['LINKAGE SECTION.', *linkage]
    lines += [f'PROCEDURE DIVISION{using}.', *['    ' + s for s in procedure], '    GOBACK.', f'END PROGRAM {name}.']
    return lines


def main_program(read, procedure, same=False):
    head = ['IDENTIFICATION DIVISION.', 'PROGRAM-ID. T.', 'ENVIRONMENT DIVISION.', 'INPUT-OUTPUT SECTION.', 'FILE-CONTROL.',
            "    SELECT F ASSIGN TO 'f.out'.", *(["    SELECT G ASSIGN TO 'g.out'.", 'I-O-CONTROL.', '    SAME RECORD AREA FOR F G.'] if same else []),
            'DATA DIVISION.', 'FILE SECTION.', 'FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.', '01 R.', '    05 R1 PIC X(3).', '    05 R2 PIC X(3).',
            *(['FD G.', '01 GR PIC X(9).'] if same else []),
            'WORKING-STORAGE SECTION.', '01 L PIC 9.', '01 N PIC 9.']
    body = ['OPEN OUTPUT F', f"MOVE '{read}' TO R", f'MOVE {len(read)} TO L', 'WRITE R', 'CLOSE F', 'OPEN INPUT F', 'READ F', *procedure]
    return head + ['PROCEDURE DIVISION.', *['    ' + s for s in body], '    GOBACK.', 'END PROGRAM T.']


def sub(name, size, procedure, data=()):
    return program(name, list(data), procedure, [f'01 A PIC X({size}).'], ' USING A')



W = ['WORKING-STORAGE SECTION.', '01 M PIC X(8).', '01 N PIC 9.']
def mainx(read, extra, proc):
    m = main_program(read, proc)
    i = m.index('01 N PIC 9.')
    return m[:i+1] + extra + m[i+1:]
TAIL = ['01 A.', '    05 K PIC 9.', '    05 E PIC X OCCURS 1 TO 3 DEPENDING ON K.', '    05 Z PIC X(2).']
CASES = {
 # end of the record: R(5:N), N=2, A of 3 of which SUB uses 2
 'end-of-record': main_program('GHIJKL', ['MOVE 2 TO N', "CALL 'SUB' USING R(5:N)"]) + sub('SUB', 3, ["DISPLAY A(1:2) '|'"]),
 'end-of-record-equal-then': main_program('GHIJKL', ['MOVE 3 TO N', "CALL 'SUB' USING R(4:N)", 'MOVE 2 TO N', "CALL 'SUB' USING R(5:N)"]) + sub('SUB', 3, ["DISPLAY A(1:2) '|'"]),
 'renames': mainx('GHI', ['01 W.', '    05 W1 PIC X(2).', '    05 W2 PIC X(2).', '66 W66 RENAMES W1 THRU W2.'], ["MOVE 'WXYZ' TO W", "CALL 'SUB' USING W66", 'DISPLAY W']) + sub('SUB', 4, ["DISPLAY A", "CALL 'SUB2' USING A"]) + sub('SUB2', 6, ["DISPLAY 'IN'"]),
 'slides': mainx('GHI', ['01 W PIC X(6) VALUE "1ABCDE".'], ["CALL 'SUB' USING W"]) + program('SUB', [], ["CALL 'SUB2' USING Z", 'DISPLAY Z'], TAIL, ' USING A') + sub('SUB2', 6, ["DISPLAY 'IN'"]),
 'ws-in-same-run': mainx('GHI', ['01 W PIC X(6) VALUE "UVWXYZ".'], ['MOVE 2 TO N', "CALL 'SUB' USING W(1:N)"]) + sub('SUB', 3, ["DISPLAY A '|'"]),
 'lit-longer-than-item': main_program('GHIJKL', ['MOVE 2 TO N', "CALL 'SUB' USING R1(1:N)"]) + sub('SUB', 6, ["DISPLAY A '|'"]),
 'item-longer-than-item': main_program('GHIJKL', ['MOVE 2 TO N', "MOVE 'SUB' TO M", "CALL M USING R1(1:N)"]) + sub('SUB', 6, ["DISPLAY A '|'"]),
 'item-part': main_program('GHIJKL', ['MOVE 2 TO N', "MOVE 'SUB' TO M", "CALL M USING R(1:N)"]) + sub('SUB', 3, ["DISPLAY A '|'"]),
 'group-shared': main_program('GHIJKL', ["MOVE '12' TO R(2:2)", "CALL 'SUB' USING R1 R1"]) + program('SUB', [], ["CALL 'SUB2' USING A", "MOVE 'H' TO A1", "DISPLAY A1 A2 B"], ['01 A.', '    05 A1 PIC X.', '    05 A2 PIC 99.', '01 B PIC X(3).'], ' USING A B') + sub('SUB2', 6, ["DISPLAY 'IN'"]),
}
for k in ('item-longer-than-item','item-part'):
    CASES[k].insert(CASES[k].index('01 N PIC 9.'), '01 M PIC X(8).')

for name, lines in CASES.items():
    d = B / name
    d.mkdir(parents=True, exist_ok=True)
    (d / 'm.cbl').write_text(''.join(f'       {line}\n' for line in lines))
    ran = subprocess.run([BIN, 'run', '--dialect', 'ibm', 'm.cbl'], cwd=d, capture_output=True, text=True, timeout=60)
    print(f'== {name}\nrun {ran.returncode} {(ran.stdout + ran.stderr).strip()[:200]!r}')
    made = subprocess.run([BIN, 'java', '--dialect', 'ibm', 'm.cbl', '-o', '.'], cwd=d, capture_output=True, text=True, timeout=60)
    if made.returncode:
        print(f'java refused {made.stderr.strip()[:200]!r}')
        continue
    subprocess.run([str(JDK / 'javac'), '-d', '.', *[p.name for p in d.glob('*.java')]], cwd=d, check=True, capture_output=True)
    java = subprocess.run([str(JDK / 'java'), '-cp', '.', 'T'], cwd=d, capture_output=True, text=True, timeout=60)
    print(f'java {java.returncode} {(java.stdout + java.stderr).strip()[:200]!r}')
