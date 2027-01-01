"""The new cases of B311; the helpers are in cases309.py and cases310.py."""
from ways import case, ok, bad, stop, guide, HAS, RELEASE
from cases309 import P, F, MF, IBM, GC, MU, UX, PN, BO, LONG, CHJ, NOJ, SHOW, YN, told, graph, line, swapped
from cases310 import books
ADDUP = P('ADDUP', '', '    COMPUTE R = A + B\n    GOBACK.\n', link='01 A PIC 9(4).\n01 B PIC 9(4).\n01 R PIC 9(5).\n', using=' USING A B RETURNING R', kind='FUNCTION')
C9, C2 = '--dialect MF:VC-9.0', '--dialect MF:VC-2.3-U2'
U9, U2 = C9 + ' --rules unix-mf.toml', C2 + ' --rules unix-mf.toml'
if not RELEASE:
    # ==== Micro Focus as release 9.0 (T1402); 460 is the whole of the cases of Micro Focus, by go.sh ====
    # ---- 461 a program moved from 2.3 Update 2 to 9.0: INITIALIZE of a group with DEPENDING ON sets the occurrences up to the count, from 7.0 on all of them
    S461 = F(P('M', '01 N PIC 9 VALUE 5.\n01 G.\n   05 T PIC X OCCURS 1 TO 5 DEPENDING ON N.\n', '    MOVE ALL "A" TO G\n    MOVE 2 TO N\n    INITIALIZE G\n    MOVE 5 TO N\n    DISPLAY "[" G "]"\n    GOBACK.\n'))
    case('461-2.3', S461, C2, needs='T1402', exp=ok('[  AAA]\n'), ways='rcJ')
    case('461-9.0', S461, C9, needs='T1402', exp=ok('[     ]\n'), ways='rcJ')
    # ---- 462 T1402 x T1228: what ACCEPT left undefined, behind such an INITIALIZE: at 2.3 the occurrence behind the count has no value still
    S462 = F(P('M', '01 VN PIC X(8) VALUE "NOPE_311".\n01 N PIC 9 VALUE 5.\n01 G1 PIC X(5).\n01 G REDEFINES G1.\n   05 T PIC X OCCURS 1 TO 5 DEPENDING ON N.\n', '    ACCEPT G1 FROM ENVIRONMENT VN\n    MOVE 2 TO N\n    INITIALIZE G\n    MOVE 5 TO N\n    DISPLAY "[" T(2) "]"\n    DISPLAY "[" T(3) "]"\n    GOBACK.\n'))
    ENVJ = bad('not supported in Java')
    case('462-2.3', S462, C2, needs='T1402 T1228', exp=stop('T is used, but ACCEPT ... FROM ENVIRONMENT left it undefined', out='[ ]\n'), J=ENVJ, ways='rcJ')
    case('462-9.0', S462, C9, needs='T1402 T1228', exp=ok('[ ]\n[ ]\n'), J=ENVJ, ways='rcJ')
    # ---- 463 the incremental user moves a project from 2.3 Update 2 to 9.0: the graph with --base is the whole one
    def toml(d): return f'[project]\nname = "p"\nsources = ["src"]\n\n[copybooks]\npaths = ["."]\n\n[source]\nformat = "fixed"\ndialect = "{d}"\n'
    S463 = {'M.cbl': F(P('M', LONG + '01 X PIC X(4).\n', '    CALL "S" USING PRODUCT\n    MOVE LONGER TO X\n    DISPLAY X\n    GOBACK.\n')), 'S.cbl': F(P('S', '', '    MOVE "new" TO L\n    GOBACK.\n', link='01 L PIC X(4).\n', using=' USING L'))}
    case('463', S463, '--dialect mf:vc-2.3-u2', needs='T1402', after={'../cobaltite.toml': toml('mf:vc-9.0')}, ways='I', I=dict(told('SAME AS WHOLE'), calls=['M//#1 > S']))
    # ---- 465 T1228 x T1232: IBM: CANCEL and a CALL which only takes the part leave the rest of a short record undefined; a CALL whose parameter reaches it stops, in Java too
    PASS = guide('other-results.md', 'PROGRAM-ID. PASSPART.')
    BEHIND = 'what is after K in its record is used by SHOWALL, whose parameter B is longer, but READ left it undefined'
    LONGJ = bad('not supported in Java: CALL with K, which is shorter than B')  # the page: a parameter which is used must not be longer
    case('465-guide', PASS, IBM, exp=stop(BEHIND, out='KEY ABC\nNOT THERE\n'), J=LONGJ, ways='rcJ')
    CAN = swapped(PASS, "           CALL 'SHOWKEY' USING K\n", "           CANCEL 'OTHER'\n           CALL 'SHOWKEY' USING K\n           CANCEL 'SHOWKEY'\n")
    GIV = swapped(CAN, "           CALL 'SHOWALL' USING K\n", "           INITIALIZE N\n           CALL 'SHOWALL' USING K\n")
    UNUSED = lambda s: swapped(s, "DISPLAY 'ALL ' B '|'", "DISPLAY 'ALL'")
    case('465-cancel', CAN, IBM, needs='T1228', exp=stop(BEHIND, out='KEY ABC\nNOT THERE\n'), J=LONGJ, ways='rcJ')
    case('465-given', GIV, IBM, needs='T1228', exp=ok('KEY ABC\nNOT THERE\nALL ABC   |\n'), J=LONGJ, ways='rcJ')
    # what the program called does with the parameter does not count, only its length: so Java has it too
    case('465-unused', UNUSED(PASS), IBM, notes='L+ NOTTHERE?', exp=stop(BEHIND, out='KEY ABC\nNOT THERE\n'), ways='rcJ')
    case('465-unused-cancel', UNUSED(CAN), IBM, notes='L+ OTHER~ NOTTHERE?', needs='T1228', exp=stop(BEHIND, out='KEY ABC\nNOT THERE\n'), ways='rcJ')
    case('465-unused-given', UNUSED(GIV), IBM, notes='L+ OTHER~ NOTTHERE?', needs='T1228', exp=ok('KEY ABC\nNOT THERE\nALL\n'), ways='rcJ')
    # ---- 464 T1228 x T1232: INITIALIZE passes over a FILLER which READ left undefined: what is behind the argument has marks which are only told, so the CALL goes on; without it, and with the other items filled one by one, it stops
    SH = '    SELECT F ASSIGN TO "f.dat".\n'
    def c464(b): return F(P('M', '01 L PIC 9 VALUE 3.\n', '    OPEN OUTPUT F\n    MOVE "ABC" TO RK WRITE RK\n    CLOSE F\n    OPEN INPUT F\n    READ F\n' + b + '    CALL "TAKES" USING K\n    DISPLAY "BACK " K\n    GOBACK.\n', env=SH, fs='FD F RECORD VARYING FROM 3 TO 8 DEPENDING ON L.\n01 R.\n   05 K PIC X(3).\n   05 FILLER PIC X(2).\n   05 Z PIC X(3).\n01 RK PIC X(3).\n') + P('TAKES', '', '    DISPLAY "TAKEN"\n    GOBACK.\n', link='01 B PIC X(8).\n', using=' USING B'))
    for n, b in (('passed', '    INITIALIZE R\n'), ('spaces', '    MOVE SPACES TO R\n')): case('464-' + n, c464(b + '    MOVE "ABC" TO K\n'), IBM, needs='T1228', exp=ok('TAKEN\nBACK ABC\n'), notes='L+', ways='rcJ')
    for n, b in (('read', ''), ('items', '    MOVE SPACES TO Z\n')): case('464-' + n, c464(b), IBM, needs='T1228', exp=stop('what is after K in its record is used by TAKES, whose parameter B is longer, but READ left it undefined'), notes='L+', ways='rcJ')
    # ---- 466 T1228 x T1369 T1391: CHAIN USING an item which ACCEPT left undefined: it is never shown without a word, at the CHAIN or in the program chained
    def c466(b): return F(P('M', '01 VN PIC X(8) VALUE "NOPE_311".\n01 G PIC X(4) VALUE "OLD ".\n', '    ACCEPT G FROM ENVIRONMENT VN\n    CANCEL "OTHER"\n' + b + '    CHAIN "S" USING G.\n') + P('S', '', '    DISPLAY "[" L "]"\n    GOBACK.\n', link='01 L PIC X(4).\n', using=' USING L'))
    case('466', c466(''), exp=stop('FROM ENVIRONMENT left it undefined'), J=CHJ, assumed=PN, ways='rcJ')
    case('466-given', c466('    MOVE "new" TO G\n'), exp=ok('[new ]\n'), J=CHJ, assumed=PN, ways='rcJ')
    # a group whose FILLER ACCEPT left undefined and INITIALIZE passed over: it is moved, and that is told
    def c466f(b): return F(P('M', '01 VN PIC X(8) VALUE "NOPE_311".\n01 G.\n   05 A PIC X(2) VALUE "OL".\n   05 FILLER PIC X(2) VALUE "D!".\n', '    ACCEPT G FROM ENVIRONMENT VN\n' + b + '    CHAIN "S" USING G.\n') + P('S', '', '    DISPLAY "[" L "]"\n    GOBACK.\n', link='01 L PIC X(4).\n', using=' USING L'))
    case('466-filler', c466f('    INITIALIZE G\n'), needs='T1228', exp=ok('[  D!]\n', err='G is used, with bytes which INITIALIZE of G left as they were'), J=CHJ, assumed=PN, ways='rcJ')
    case('466-items', c466f('    MOVE SPACES TO A\n'), exp=stop('FROM ENVIRONMENT left it undefined'), J=CHJ, assumed=PN, ways='rcJ')
    # ---- 474 T1402: from 2.3 Update 2 to 9.0: FASTINIT is the default from 3.0 on: INITIALIZE copies the first element with its FILLER; before, each FILLER stays
    def c474(ws, b=''): return F(P('M', ws + '   05 E OCCURS 3.\n      10 FILLER PIC X.\n      10 V PIC X.\n', b + '    INITIALIZE G\n    DISPLAY "[" G "]"\n    GOBACK.\n'))
    for o, n, t in ((C2, '2.3', '[a c e ]\n'), (C9, '9.0', '[a a a ]\n')):
        case('474-' + n, c474('01 G.\n', '    MOVE "aBcDeF" TO G\n'), o, needs='T1402', exp=ok(t), ways='rcJ')
        # with T1228: over what ACCEPT left undefined: no FILLER gets a value of its own, so the use is told, at both
        case('474-undefined-' + n, c474('01 VN PIC X(8) VALUE "NOPE_311".\n01 G1 PIC X(6) VALUE "aBcDeF".\n01 G REDEFINES G1.\n', '    ACCEPT G1 FROM ENVIRONMENT VN\n'), o, needs='T1402 T1228', exp=ok(t, err='G is used, with bytes which INITIALIZE of G left as they were'), J=ENVJ, ways='rcJ')
        # only the named items are used, which INITIALIZE has set: nothing to tell
        case('474-named-' + n, F(P('M', '01 VN PIC X(8) VALUE "NOPE_311".\n01 G1 PIC X(6) VALUE "aBcDeF".\n01 G REDEFINES G1.\n   05 E OCCURS 3.\n      10 FILLER PIC X.\n      10 V PIC X.\n', '    ACCEPT G1 FROM ENVIRONMENT VN\n    INITIALIZE G\n    DISPLAY "[" V(1) V(2) V(3) "]"\n    GOBACK.\n')), o, needs='T1402 T1228', exp=ok('[   ]\n'), J=ENVJ, ways='rcJ')
    # ---- 475 T1402: DISPLAY of a negative number with a dialect of the mainframe: the sign behind it, from 4.0 on (DISPSIGN) in its last digit
    S475 = F('$SET DIALECT"ENTCOBOL" NOINDD NOOUTDD\n' + P('M', '01 AMOUNT PIC S9(5) VALUE -120.\n', '    DISPLAY "AMOUNT " AMOUNT\n    GOBACK.\n'))
    for o, n, t in ((C2, '2.3', 'AMOUNT 00120-\n'), (C9, '9.0', 'AMOUNT 0012}\n')): case('475-' + n, S475, o, needs='T1402', exp=ok(t), assumed='run.display-numbers' if o is C2 else '', J=bad('not supported in Java'), ways='rcJ')
# ---- 467 T1391 x T1276 T1279: CHAIN USING the longer item, whose end is behind its first description, to a parameter which a longer record redefines: as far as the operand is long
def c467(n): return F(P('M', LONG, '    CHAIN "S" USING LONGER.\n') + P('S', '', f'    DISPLAY "[" L "]"\n    DISPLAY "[" Q(1:{n}) "]"\n    GOBACK.\n', link='01 L PIC X(3).\n01 Q REDEFINES L PIC X(10).\n', using=' USING L'))
case('467-reach', c467(6), exp=ok('[AB1]\n[AB12  ]\n'), J=CHJ, assumed=PN, ways='rcJ')
case('467-beyond', c467(7), exp=stop('Q goes up to byte 7, but the program was called with something of 6 bytes', out='[AB1]\n'), J=CHJ, assumed=PN, ways='rcJ')
# ---- 468 T1391, the guide: the three programs of "A longer record which redefines the parameter"
B1, B2, B3 = (guide('calls.md', t) for t in ('01 B PIC 9(3) VALUE 123.\n', '01 C PIC 9(3) VALUE 123.\n', '01 D PIC X(5) VALUE "abcde".\n'))
case('468-number', B1, MF, fmt='FREE', exp=stop('Q goes up to byte 10, but the program was called with something of 3 bytes', out='[123]\n'), J=CHJ, assumed=PN, ways='rcJ')
case('468-larger', B2, MF, fmt='FREE', exp=ok('[0000000123]\n'), J=CHJ, assumed=PN, ways='rcJ')
case('468-named', B3, MF, fmt='FREE', exp=ok('[abc][abcde     ]\n'), J=CHJ, assumed=PN, ways='rcJ')
# ---- 469 T1306, the guide: COPY in a comment-entry is text: with the copybook and without it, nothing is told, and the graph has no edge; with DOSVS it is a COPY
WR = guide('copybooks.md', 'AUTHOR. COPY WHO.')
WHO = {'WHO.cpy': F('SMITH.')}
for o, n in ((IBM, 'IBM'), (MF, 'MF'), (GC, 'GC')):
    case('469-there-' + n, WR, o + ' --preprocess', files=WHO, exp=ok('RAN\n'), k=told(no=['WHO', 'problem: ', 'uncertain: ']), G=books(), ways='rcJkG' + ('B' if n == 'GC' else ''))
    case('469-missing-' + n, WR, o + ' --preprocess', exp=ok('RAN\n'), k=told(no=['WHO', 'problem: ', 'uncertain: ']), G=books(), ways='rkG')
DOS = '      $SET DOSVS\n' + WR
case('469-dosvs', DOS, MF + ' --preprocess', files=WHO, ways='G', G=books(('COPY', line(DOS, 'COPY WHO'), 'WHO.cpy')))
# ---- 470 T1390 x T1306 T1323: COPY and REPLACE behind the program name are statements, and the header behind them is a header
WS470 = {'WS.cpy': F('DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC X(4) VALUE "ws".')}
S470 = F('IDENTIFICATION DIVISION.\nPROGRAM-ID. M. COPY WS. PROCEDURE DIVISION.\n    DISPLAY N\n    GOBACK.\n')
R470 = F('IDENTIFICATION DIVISION.\nPROGRAM-ID. M. REPLACE =="o"== BY =="n"==. PROCEDURE DIVISION.\n    DISPLAY "o"\n    GOBACK.\n')
for o, n in ((MF, 'MF'), (IBM, 'IBM'), (GC, 'GC')):
    w = 'B' if n == 'GC' else ''
    case('470-copy-' + n, S470, o + ' --preprocess', needs='T1390', files=WS470, exp=ok('ws  \n'), k=told(no=['problem: ', 'uncertain: ']), G=books(('COPY', 2, 'WS.cpy')), ways='rcJkG' + w)
    case('470-replace-' + n, R470, o + ' --preprocess', needs='T1390', exp=ok('n\n'), ways='rcJ' + w)
# ---- 471 T1390 x T1265 T1223: a program found by its file, whose headers stand behind its name: it did nothing, without a word; its LOCAL-STORAGE begins anew in each CALL
S471 = {'M.cbl': F(P('M', '', '    CALL "COUNTS"\n    CALL "COUNTS"\n    STOP RUN.\n')), 'COUNTS.cbl': F('IDENTIFICATION DIVISION.\nPROGRAM-ID. COUNT-IT. DATA DIVISION. LOCAL-STORAGE SECTION.\n01 K PIC 9 VALUE 1.\nPROCEDURE DIVISION.\n    ADD 1 TO K\n    DISPLAY K\n    GOBACK.\n')}
case('471', S471, needs='T1390', exp=ok('2\n2\n'), assumed=PN, ways='rcJ')
# ---- 472 T1390: a header behind AUTHOR is a comment: the program does nothing, and says so
case('472', F('IDENTIFICATION DIVISION.\nPROGRAM-ID. SHOW.\nAUTHOR. SMITH. PROCEDURE DIVISION.\n    DISPLAY "shown"\n    GOBACK.\n'), needs='T1390', exp=ok('', err='PROCEDURE DIVISION'), k=told('PROCEDURE DIVISION'), ways='rk')
# ---- 473 T1285 x T1306: the graph of format 30: CBL_READ_FILE with the literal flags 128 does not write the buffer; the flags change, and the graph with --base is the whole one
def c473(f): return F(P('M', '01 FH PIC X(4) COMP-5 VALUE 0.\n01 FO PIC X(8) COMP-X VALUE 0.\n01 BC PIC X(4) COMP-X VALUE 0.\n01 BUF PIC X(5) VALUE "HELLO".\n', f'    CALL "CBL_READ_FILE" USING FH FO BC X"{f}" BUF\n    DISPLAY BUF\n    GOBACK.\n'))
case('473-size', c473('80'), ways='G', G=dict(told(), not_uses={'CBL_READ_FILE': ['BUF']}))
case('473-read', c473('00'), ways='G', G=dict(told(), reach={'M//#2': ['M//#1']}))
case('473-base', c473('00'), MF, after={'M.cbl': c473('80')}, ways='I', I=dict(told('SAME AS WHOLE'), calls=['M//#1 > routine:CBL_READ_FILE']))
# ---- 476 T1282, the guide: STOCK: RETRYLOCK before the outer program, and NORETRYLOCK before the contained one
ST = guide('directives.md', 'PROGRAM-ID. STOCK.'); NR = swapped(ST, '       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SHOWS.\n', '      $SET NORETRYLOCK\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SHOWS.\n')
case('476-waits', ST, exp=stop('READ of a record of the file LISTING: another file of the same run unit has locked it'), assumed=PN, ways='rcJ')
case('476-status', NR, exp=ok('in use\n'), assumed=PN, ways='rcJ')
# ---- 477 T1339 x T1125 T1228: beside a function which only computes an operand without a value: the run stops where the expression is reached, and not where it is left out
def c477(a, s): return F(ADDUP + P('M', f'01 A PIC 9 VALUE {a}.\n01 VN PIC X(8) VALUE "NOPE_311".\n01 UX PIC X(4).\n01 U REDEFINES UX PIC 9(4).\n01 X PIC 9(4) VALUE 2.\n01 Z PIC 9(5) VALUE 0.\n', '    ACCEPT UX FROM ENVIRONMENT VN\n    DISPLAY "M"\n' + s + '    STOP RUN.\n', repo='ADDUP'))
CO = '    IF A = 1\n        COMPUTE Z = U + ADDUP (X 1)\n        DISPLAY Z\n    ELSE DISPLAY "NO" END-IF\n'
UND = 'left it undefined'
case('477-reached', c477(1, CO), exp=stop(UND, out='M\n'), J=bad(NOJ('ADDUP')), assumed=BO, ways='rcJ')
case('477-left-out', c477(0, CO), exp=ok('M\nNO\n'), J=bad(NOJ('ADDUP')), assumed=BO, ways='rcJ')
case('477-argument', c477(1, '    COMPUTE Z = X + ADDUP (U 1)\n    DISPLAY Z\n'), exp=stop(UND, out='M\n'), J=bad(NOJ('ADDUP')), assumed=BO, ways='rcJ')
# ---- 478 T1339, the guide: beside operands, receivers and other functions; the refusal, and its remedy
F1, F2, F3 = guide('functions.md', 'COMPUTE Z = ADDUP (1 2) + ADDUP (3 4).'), guide('functions.md', 'COMPUTE Z = X + NARROW (X).'), guide('functions.md', 'MOVE NARROW (X) TO N.')
case('478', F1, MF, fmt='FREE', exp=ok('00054\n00010\n0054\n'), J=bad(NOJ('ADDUP')), assumed=BO, ways='rcJ')
case('478-refused', F2, MF, fmt='FREE', exp=bad(guide('functions.md', 'the function NARROW can change the operand X beside it').strip('\n')), J=bad('NARROW'), ways='rcJ')
case('478-remedy', F3, MF, fmt='FREE', exp=ok('00025\n'), J=bad(NOJ('NARROW')), assumed=BO, ways='rcJ')
