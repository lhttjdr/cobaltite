"""The new cases of B310; the helpers and the cases which stay are in cases309.py."""
from ways import case, ok, bad, stop, guide, HAS
from cases309 import *  # noqa
from cases309 import P, F, MF, IBM, GC, MU, MW, UX, WX, PN, BO, KEEPS, S431, TWOS, PROTO, LONG, CHJ, told, graph, line, swapped, INC, shares
books = lambda *b, **k: dict(told(), books=[list(x) for x in b], **k)
# ---- 438 T1135 x T1309: MOVE of a pointer to ADDRESS OF a record of LINKAGE, in Java too; the next CALL starts without the address, or keeps it with STICKY-LINKAGE
def c438(h=''): return F(h + P('M', '01 X PIC X(4) VALUE "ABCD".\n01 PX USAGE POINTER.\n01 K PIC 9 VALUE 1.\n', '    MOVE ADDRESS OF X TO PX\n    CALL "S" USING PX K\n    MOVE 2 TO K\n    CALL "S" USING PX K\n    GOBACK.\n') + P('S', '', '    IF K = 1 MOVE PP TO ADDRESS OF L END-IF\n    DISPLAY L\n    GOBACK.\n', link='01 PP USAGE POINTER.\n01 K PIC 9.\n01 L PIC X(4).\n', using=' USING PP K'))
case('438', c438(), exp=stop('L is used, but it has no address', out='ABCD\n'), assumed=BO + ', ' + PN, ways='rcJ')
case('438-sticky', c438('$SET STICKY-LINKAGE"2"\n'), exp=ok('ABCD\nABCD\n'), assumed=BO + ', ' + PN, ways='rcJ')
# ---- 440 T1265 x T1135: the program which is found by its file, beside a copy of it, has a record of LINKAGE which gets an address: Java refused it
R440 = F(P('RATES', '01 W PIC X(4) VALUE "new ".\n', '    SET ADDRESS OF L TO ADDRESS OF W\n    DISPLAY L "rates"\n    GOBACK.\n', link='01 L PIC X(4).\n'))
S440 = {'START.cbl': F(P('START-RATES', '', '    CALL "RATES"\n    CANCEL "RATES"\n    CALL "RATES"\n    STOP RUN.\n')), 'RATES-OLD.cbl': F(P('RATES', '', '    DISPLAY "old rates"\n    GOBACK.\n')), 'RATES.cbl': R440}
case('440', S440, exp=ok('new rates\nnew rates\n'), assumed=PN, ways='rcJ')
# ---- 442 T1385 x T1135: PERFORM VARYING ... AFTER whose FROM and BY have items at an address; the numbers of the guide
S442 = F(P('M', '01 X PIC X(2) VALUE "11".\n', '    CALL "S" USING X\n    GOBACK.\n') + P('S', '01 I PIC 9.\n01 J PIC 9.\n01 K PIC 9.\n01 W PIC X(2) VALUE "11".\n', '    SET ADDRESS OF L TO ADDRESS OF W\n    PERFORM SHOW-IT VARYING I FROM LM + 1 BY LO + 1 UNTIL I > 4\n        AFTER J FROM LM + LO BY LO + 1 UNTIL J > 3\n        AFTER K FROM J + 1 BY LO + 2 UNTIL K > 6\n    GOBACK.\nSHOW-IT.\n    DISPLAY I J K.\n', link='01 LX PIC X(2).\n01 L.\n   05 LM PIC 9.\n   05 LO PIC 9.\n', using=' USING LX'))
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('442-' + n, S442, o, exp=ok('223\n226\n423\n426\n'), assumed=PN if n == 'MF' else '', notes='I+ J+ K+', ways='rcJ')
# ---- 444 T1265 x CHAIN (306): CHAIN takes the program whose file has the name
S444 = {'START.cbl': F(P('START-RATES', '', '    CHAIN "RATES".\n')), 'RATES-OLD.cbl': S440['RATES-OLD.cbl'], 'RATES.cbl': F(P('RATES', '', '    DISPLAY "rates"\n    GOBACK.\n'))}
case('444', S444, exp=ok('rates\n'), J=CHJ, assumed=PN, ways='rcJ')
# ---- 445 T1323 x COPY: the REPLACE of the first program changes what COPY brings into it, and not what the same COPY brings into the second
S445 = F('REPLACE =="tax"== BY =="duty"==.\n' + P('M', '', '    COPY MSG.\n    CALL "S"\n    STOP RUN.\n') + P('S', '', '    COPY MSG.\n    GOBACK.\n'))
for o, n, t in ((MF, 'MF', 'duty\ntax\n'), (IBM, 'IBM', 'duty\ntax\n'), (GC, 'GC', 'duty\nduty\n')): case('445-' + n, S445, o + ' --preprocess', files={'MSG.cpy': F('    DISPLAY "tax".')}, exp=ok(t), assumed=PN if n == 'MF' else '', ways='rcJ' + ('B' if n == 'GC' else ''))
# with T1316: the second program has the text by EXEC SQL INCLUDE, and no REPLACE any more; the graph with T1306
S445I = S445.replace('           COPY MSG.\n           GOBACK.', INC('MSG').replace('    EXEC', '           EXEC') + '           GOBACK.'); assert 'INCLUDE MSG' in S445I
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('445-include-' + n, S445I, o + ' --preprocess --sql oracle', files={'MSG.cpy': F('    DISPLAY "tax".')}, exp=ok('duty\ntax\n'), assumed=PN if n == 'MF' else '', ways='rcJ')
case('445-graph', S445I, MF + ' --preprocess', needs='T1306', files={'MSG.cpy': F('    DISPLAY "tax".')}, ways='G', G=books(('COPY', line(S445I, 'COPY MSG'), 'MSG.cpy'), ('INCLUDE', line(S445I, 'INCLUDE MSG'), 'MSG.cpy')))
# ---- 459 T1135 x T1156 (309): in a called program, in Java too: a SET with several receivers, of which the first moves the record with the subscript of the second; twice, as each CALL starts without the addresses
S459 = F(P('M', '01 R1 PIC X VALUE "1".\n01 R2 PIC X VALUE "2".\n', '    CALL "S" USING R1 R2\n    CALL "S" USING R1 R2\n    GOBACK.\n') + P('S', '01 Q USAGE POINTER.\n01 G.\n   05 QE USAGE POINTER OCCURS 2.\n', '    SET QE(1) QE(2) TO NULL\n    SET ADDRESS OF NODE TO ADDRESS OF A\n    SET Q TO ADDRESS OF B\n    SET ADDRESS OF NODE QE(KD) TO Q\n    IF QE(1) = Q DISPLAY "first" END-IF\n    IF QE(2) = Q DISPLAY "second" END-IF\n    DISPLAY KD\n    GOBACK.\n', link='01 A PIC X.\n01 B PIC X.\n01 NODE PIC X.\n01 D REDEFINES NODE.\n   05 KD PIC 9.\n', using=' USING A B'))
case('459', S459, exp=ok('second\n2\nsecond\n2\n'), assumed=BO + ', ' + PN, ways='rcJ')
# the stop of URR061 in such a record, and what comes before it: a record without an address shares nothing and is told by its name (SHS-210)
def c459(s): return F(P('M', '01 X PIC X.\n', '    CALL "S" USING X\n    GOBACK.\n') + P('S', '01 W.\n   05 WP USAGE POINTER.\n', s + '    DISPLAY "before"\n    SET B OF NODE TO A OF NODE\n    DISPLAY "after"\n    GOBACK.\n', link='01 LX PIC X.\n01 NODE.\n   05 A USAGE POINTER.\n   05 B REDEFINES A USAGE POINTER.\n', using=' USING LX'))
case('459-shared', c459('    SET WP TO NULL\n    SET ADDRESS OF NODE TO ADDRESS OF W\n'), exp=stop(shares('A', 'B'), out='before\n'), assumed=BO + ', ' + PN, ways='rcJ')
case('459-none', c459('    IF LX = "?" SET ADDRESS OF NODE TO ADDRESS OF W END-IF\n'), exp=stop('NODE is used, but it has no address', out='before\n'), assumed=BO + ', ' + PN, ways='rcJ')
# ==== not certain ====
# ---- 446 T1279 x T1150: a name in other letters is not found on UNIX: a run-time error, 255; with the rules of Windows it is found
S446 = F(P('M', '', '    CALL "SUB"\n    STOP RUN.\n') + KEEPS)
case('446-unix', S446, MU, files=UX, exp=stop('there is no program "SUB"'), notes='SUB? C+', ways='rcJ')
case('446-windows', S446, MW, files=WX, exp=ok('sub 1\n'), notes='C+', ways='rcJ')
# ---- 447 T1279 x T1331: the platform of the rules gives the branch and the number of the exit status: 255 and 32
S447 = F(P('M', '', '>>IF __unix DEFINED\n    DISPLAY "unix"\n>>ELSE\n    DISPLAY "windows"\n>>END-IF\n    CALL "NOSUCH"\n    STOP RUN.\n'))
case('447-unix', S447, MU, needs='T1331', files=UX, exp=stop('there is no program "NOSUCH"', out='unix\n'), notes='NOSUCH?', ways='rcJ')
case('447-windows', S447, MW, needs='T1331', files=WX, exp=stop('there is no program "NOSUCH"', out='windows\n'), notes='NOSUCH?', ways='rcJ')
# ---- 449 T1306 x T1316: the graph has an edge for each statement which copies the member in, with its form and line
B449 = [('COPY', line(S431, 'COPY TWOS'), 'TWOS.cpy'), ('INCLUDE', line(S431, 'INCLUDE TWOS'), 'TWOS.cpy'), ('INCLUDE', line(S431, 'INCLUDE TWOS', 2), 'TWOS.cpy')]
case('449', S431, MF + ' --preprocess', needs='T1306', files={'TWOS.cpy': TWOS}, after={'../TWOS.cpy': F('    MOVE A TO N.')}, ways='GI', I=dict(told('SAME AS WHOLE'), calls=[]), G=books(*B449))
# ---- 450 T1306 x T1331: a book in each branch of >>IF __unix: both without a platform, the one which counts with it
S450 = F(P('M', '>>IF __unix DEFINED\n    COPY BOOKU.\n>>ELSE\n    EXEC SQL INCLUDE BOOKW END-EXEC.\n>>END-IF\n', '    DISPLAY N\n    GOBACK.\n'))
F450 = {'BOOKU.cpy': F('01 N PIC X(4) VALUE "unix".'), 'BOOKW.cpy': F('01 N PIC X(4) VALUE "wind".')}
BU, BW = ('COPY', line(S450, 'COPY BOOKU'), 'BOOKU.cpy'), ('INCLUDE', line(S450, 'INCLUDE BOOKW'), 'BOOKW.cpy')
case('450-none', S450, MF + ' --preprocess', needs='T1306 T1331', files=F450, ways='G', G=books(BU, BW, warns=['>>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles']))  # units.md: the refusal as a warning
case('450-unix', S450, MU + ' --preprocess', needs='T1306 T1331', files={**F450, **UX}, ways='rG', exp=ok('unix\n'), G=books(BU))
# ---- 451 T1306 x T1178: a book with a mistake in its entry is a book of the program all the same
S451 = F(P('M', '01 N\n    COPY PART.\n', '    GOBACK.\n'))
case('451', S451, MF + ' --preprocess', needs='T1306', files={'PART.cpy': F('PIC X(6) VALU "A".')}, ways='kG', k=dict(told('PART.cpy:1:22: problem: not understood: "A"'), code=1), G=books(('COPY', line(S451, 'COPY PART'), 'PART.cpy')))
# ---- 452 T1278 x T1265: a program prototype beside a program and its copy with one PROGRAM-ID: the CALL is held against the prototype and takes the program of the file
P1OF = lambda t: F(P('P1', '', f'    DISPLAY "{t} " X\n    GOBACK.\n', link='01 X PIC X(4).\n', using=' USING X'))
S452 = {'M.cbl': F(PROTO + P('M', '01 A PIC X(4) VALUE "abcd".\n', '    CALL "P1" USING A\n    STOP RUN.\n')), 'P1-OLD.cbl': P1OF('old'), 'P1.cbl': P1OF('new')}
case('452', S452, exp=ok('new abcd\n'), assumed=PN, ways='rcJ')
# ---- 453 T1369 x T1309: one table of moves for MOVE and CHAIN: a pointer goes to a pointer, and check tells nothing; to a number it does not
def c453(to): return F(P('M', '01 X PIC X(4) VALUE "ABCD".\n01 P1 USAGE POINTER.\n01 P3 USAGE POINTER.\n01 N PIC 9(9).\n', f'    SET P1 TO ADDRESS OF X\n    MOVE P1 TO {to}\n    IF P3 = P1 DISPLAY "same" END-IF\n    GOBACK.\n'))
case('453-pointer', c453('P3'), needs='T1369', exp=ok('same\n'), assumed=BO, k=told(no='problem: '), K=ok(), ways='rcJkK')
case('453-number', c453('N'), needs='T1369', k=dict(told(['problem: ', 'P1']), code=1), ways='k')
# ---- 454 T1369 x T1265: the value goes to the parameter of the program whose file has the name: that of the copy has another picture
S454 = {'START.cbl': F(P('START-RATES', '01 A PIC 9(3) VALUE 12.\n', '    CHAIN "RATES" USING A.\n')), 'RATES-OLD.cbl': F(P('RATES', '', '    DISPLAY "old " B\n    GOBACK.\n', link='01 B PIC 9(2).\n', using=' USING B')), 'RATES.cbl': F(P('RATES', '', '    DISPLAY "new " B\n    GOBACK.\n', link='01 B PIC 9(5).\n', using=' USING B'))}
case('454', S454, needs='T1369', exp=ok('new 00012\n'), J=CHJ, assumed=PN, ways='rcJ')
