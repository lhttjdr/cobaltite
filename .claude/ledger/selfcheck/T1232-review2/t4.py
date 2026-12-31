import re
s=open('mytry.py').read(); a,b=s.split("\nfor name, lines in CASES.items():\n")
a+='''
def owner():
    m = main_program('GHIJKL', [])
    m[1] = 'PROGRAM-ID. OWNER RECURSIVE.'
    i = m.index('PROCEDURE DIVISION.')
    m[i-1:i] = ['01 N PIC 9.', '01 TIMES PIC 9 VALUE 0.']
    i = m.index('PROCEDURE DIVISION.')
    return m[:i] + ['PROCEDURE DIVISION.', '    IF TIMES = 0', '      MOVE 1 TO TIMES', '      OPEN OUTPUT F', "      MOVE 'GHIJKL' TO R", '      MOVE 6 TO L', '      WRITE R', "      MOVE 'MNO' TO R", '      MOVE 3 TO L', '      WRITE R', '      CLOSE F', '      OPEN INPUT F', '      READ F', "      CALL 'SUB' USING R1", '    ELSE', '      READ F', '    END-IF', '    GOBACK.', 'END PROGRAM OWNER.']
def seq(sub_procs):
    m = mainx('GHI', ['01 W PIC X(3) VALUE "UVW".'], sub_procs)
    return m
CASES = {
 'reread': program('T', [], ["CALL 'OWNER'"]) + owner() + sub('SUB RECURSIVE', 3, ["DISPLAY A", "CALL 'OWNER'", "DISPLAY A", "CALL 'SUB2' USING A", "DISPLAY 'BACK'"]) + sub('SUB2', 6, ["DISPLAY 'IN'"]),
 'then-ws': seq(["CALL 'SUB' USING R1", "CALL 'SUB' USING W"]) + sub('SUB', 3, ["MOVE 'Q' TO A(1:1)", 'DISPLAY A', "CALL 'SUB2' USING A A"]) + program('SUB2', [], ["DISPLAY 'IN'"], ['01 A PIC X(3).', '01 B PIC X(3).'], ' USING A B'),
 'recursive': seq(["CALL 'SUB' USING W"]) + ['IDENTIFICATION DIVISION.', 'PROGRAM-ID. SUB RECURSIVE.', 'DATA DIVISION.', 'WORKING-STORAGE SECTION.', '01 K PIC 9 VALUE 0.', '01 X PIC X(3) VALUE "XXX".', 'LINKAGE SECTION.', '01 A PIC X(3).', 'PROCEDURE DIVISION USING A.', '    ADD 1 TO K', '    IF K = 1', "      CALL 'SUB' USING X", '    END-IF', '    DISPLAY A', "    CALL 'SUB2' USING A", '    GOBACK.', 'END PROGRAM SUB.'] + sub('SUB2', 6, ["DISPLAY 'IN'"]),
}
for c in CASES.values():
    c[:] = [l.replace('END PROGRAM SUB RECURSIVE.', 'END PROGRAM SUB.') for l in c]
'''
exec(compile(a+"\nfor name, lines in CASES.items():\n"+b,'t','exec'))
