from ways import case, ok, bad, CASES
def F(t):
    """Fixed format: a line which begins with 'D ' or '$' has that in column 7, '*' a comment; else the text begins in column 8."""
    o = []
    for l in t.strip('\n').split('\n'):
        o.append('      ' + l if l[:1] in '$*' and l else '      D' + l[1:] if l[:2] == 'D ' or l == 'D' else ('       ' + l).rstrip())
    assert all(len(x) <= 72 for x in o), [x for x in o if len(x) > 72]
    return '\n'.join(o) + '\n'
def P(name, ws='', body='', *, link='', using='', env='', fs='', end=True, debug=False, inner='', head='', special=''):
    conf = ''
    if debug or special: conf = 'CONFIGURATION SECTION.\n' + ('SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n' if debug else '') + (('SPECIAL-NAMES.\n' + special) if special else '')
    e = ('ENVIRONMENT DIVISION.\n' + conf + (('INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n' + env) if env else '')) if conf or env else ''
    d = ('FILE SECTION.\n' + fs if fs else '') + ('WORKING-STORAGE SECTION.\n' + ws if ws else '') + ('LINKAGE SECTION.\n' + link if link else '')
    return head + f'IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\n' + e + ('DATA DIVISION.\n' + d if d else '') + f'PROCEDURE DIVISION{using}.\n' + body.rstrip('\n') + '\n' + inner + (f'END PROGRAM {name}.\n' if end else '')
told = lambda err=(), no=(): dict(ok(None, err=err, no=no), ok=None)
graph = lambda *calls, **k: dict(told(), calls=list(calls), **k)
def by(ways, err): return dict(bad(err), by=ways.split())  # check --for: which ways are refused, with which words
ANYJ = 'not supported in Java: X, whose length is that of the argument (ANY LENGTH); run and compile have it'
CHJ = 'not supported in Java: CHAIN is not executed yet'
CICSJ = 'not supported in Java: EXEC CICS'
clean = told(no='problem: ')
MF, IBM, GC = '--dialect MF', '--dialect IBM', '--dialect GC'
N = lambda i, p='P': f'FUNCTION NUMVAL({p}({i}:1))'
QR = '01 Q PIC 9.\n01 R PIC S99 SIGN LEADING SEPARATE.\n'
DIV = '    DIVIDE -7 BY 2 GIVING Q REMAINDER R\n'
RC = '01 R PIC S99 SIGN LEADING SEPARATE.\n'
# ---- 303 T1195 x T1203 x T1213: the directive goes on into the contained program with RETURNING; the DIVIDE of a debugging line counts by its place
def c303(debug, late=False):
    s = '$SET REMAINDER"2"\n'
    inner = ('' if late else s) + P('C', '01 Q PIC 9.\n', 'D    DISPLAY "in C"\n' + (DIV + s if late else '') + ('' if late else DIV) + '    GOBACK.\n', link=RC, using=' RETURNING R')
    return P('M', QR, 'D' + DIV[1:] + 'D    DISPLAY "M " Q " " R\n    CALL "C" RETURNING R\n    DISPLAY "C " R\n    GOBACK.\n', debug=debug, inner=inner)
case('303-debug', F(c303(True)), exp=ok('M 3 -13\nin C\nC -01\n'), ways='rcJKLGF', K=ok(), L=clean, F=ok(), G=graph('M//#3 > M/C'))
case('303-plain', F(c303(False)), exp=ok('C -01\n'), ways='rcJKLG', K=ok(), L=clean, G=graph('M//#1 > M/C'))
case('303-late', F(c303(True, True)), exp=ok('M 3 -13\nin C\nC -13\n'), ways='rcJ')
# ---- 304 T1195 x T1213: a switch on a debugging line is a use of it only with the clause
def c304(debug): return P('M', '', '    DISPLAY "A"\nD    SET S1 TO ON\n$SET SWITCH-TYPE"2"\n    IF ON1 DISPLAY "ON" ELSE DISPLAY "OFF" END-IF\n    GOBACK.\n', debug=debug, special='    SWITCH-1 IS S1 ON STATUS IS ON1 OFF STATUS IS OFF1.\n')
case('304-plain', F(c304(False)), exp=ok('A\nOFF\n'), ways='rcJK', K=ok())
case('304-debug', F(c304(True)), exp=bad('a program has one kind of switches here'), ways='rcJK', K=bad('a program has one kind of switches here'))
# ---- 305 T1195 x T1223: each source file has its own directives; the program found by its file name, CANCEL by it, then the own name
M305 = P('M', QR, DIV + '    DISPLAY "M " Q " " R\n    CALL "ORDERS"\n    CALL "ORDERS"\n    CANCEL "ORDERS"\n    CALL "TAKE-ORDER"\n' + DIV + '    DISPLAY "M " Q " " R\n    GOBACK.\n', head='$SET REMAINDER"2"\n')
O305 = P('TAKE-ORDER', QR + '01 N PIC 9 VALUE 0.\n', '    ADD 1 TO N\n' + DIV + '    DISPLAY "O" N " " R\n    GOBACK.\n')
case('305', {'M.cbl': F(M305), 'ORDERS.cbl': F(O305)}, exp=ok('M 3 -01\nO1 -13\nO2 -13\nO1 -13\nM 3 -01\n'), ways='rcJKLG', K=ok(), L=clean, G=graph('M//#3 > TAKE-ORDER', 'M//#4 > TAKE-ORDER', 'M//#6 > TAKE-ORDER'))
# ---- 306 T1195 x T1242: DIVIDE into elements whose subscript has a part, under both directives
B306 = f'    DIVIDE -7 BY 2 GIVING Q({N(1)})\n        REMAINDER R({N(2)})\n    DISPLAY Q(2) " " R(3)\n$SET REMAINDER"2"\n    DIVIDE -7 BY 2 GIVING Q({N(1)})\n        REMAINDER R({N(3)})\n    DISPLAY Q(1) Q(2) Q(3) " " R(1) R(2) R(3)\n    GOBACK.\n'
case('306', F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 Q PIC 9 OCCURS 3 VALUE 0.\n   05 R PIC S99 SIGN LEADING SEPARATE OCCURS 3 VALUE 0.\n', B306)), exp=ok('3 -13\n030 -01+00-13\n'), ways='rcJK', K=ok())
# ---- 307 T1195 x T1254: HOST-NUMMOVE and NOIOCONV between two WRITE FROM
SEL = '    SELECT F ASSIGN TO "f.dat".\n'
W307 = '01 G.\n   05 S PIC 9(4).\n'
def c307(b): return P('M', W307, '    MOVE "1a2b" TO G\n    OPEN OUTPUT F\n    WRITE R FROM S\n' + b + '    WRITE R FROM S\n    CLOSE F\n    DISPLAY "END"\n    GOBACK.\n', env=SEL, fs='FD F.\n01 R PIC X(6).\n')
NUMM = 'moving S with HOST-NUMMOVE, as its characters are not a valid number'
case('307-stop', F(c307('$SET HOST-NUMMOVE\n')), exp=bad(NUMM, files={'f.dat': '1a2b  '}), ways='rcJ')
case('307-ioconv', F(c307('$SET HOST-NUMMOVE NOIOCONV\n')), exp=ok('END\n', files={'f.dat': '1a2b  1a2b  '}), ways='rcJ')
case('307-off', F(c307('$SET HOST-NUMMOVE\n    MOVE "0123" TO G\n    WRITE R FROM S\n$SET NOHOST-NUMMOVE\n    MOVE "3c4d" TO G\n')), exp=ok('END\n', files={'f.dat': '1a2b  0123  3c4d  '}), ways='rcJ')
# ---- 308 T1203 x T1242 x ANY LENGTH: arguments and the item of RETURNING are elements whose subscript has a part
def c308(anyl):
    b = f'    CALL "C" USING T({N(1)})\n        RETURNING R({N(2)})\n' + (f'    CALL "C" USING T({N(1)})(2:3)\n        RETURNING R({N(3)})\n' if anyl else '') + '    DISPLAY R(1) R(2) R(3)\n    GOBACK.\n'
    c = P('C', '', ('    MOVE FUNCTION LENGTH(X) TO L\n' if anyl else '    COMPUTE L = FUNCTION NUMVAL(X) + 1\n') + '    GOBACK.\n', link=('01 X PIC X ANY LENGTH.\n' if anyl else '01 X PIC X(5).\n') + '01 L PIC 9(3).\n', using=' USING X RETURNING L')
    return P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 T PIC X(5) OCCURS 3 VALUE "00041".\n   05 R PIC 9(3) OCCURS 3 VALUE 0.\n', b, inner=c)
case('308-fixed', F(c308(False)), exp=ok('000000042\n'), ways='rcJKLG', K=ok(), L=clean, G=graph('M//#1 > M/C'))
case('308-any', F(c308(True)), exp=ok('003000005\n'), J=bad(ANYJ), K=by('java', ANYJ), ways='rcJK')
# ---- 309 a batch: a program found by its file name, its contained one with RETURNING, WRITE FROM a group and a literal, a debugging line
M309 = P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 LN PIC X(8) OCCURS 3.\n01 E PIC X VALUE "N".\n', '    MOVE "apple" TO LN(1) MOVE "pear" TO LN(2)\n    MOVE "END" TO LN(3)\n    CALL "ORDERS" USING LN(' + N(3) + ')\n    CALL "ORDERS" USING LN(' + N(1) + ')\n    CALL "ORDERS" USING LN(' + N(2) + ')\n    OPEN INPUT I\n    PERFORM UNTIL E = "Y"\n        READ I AT END MOVE "Y" TO E\n          NOT AT END DISPLAY "[" IREC "]"\n        END-READ\n    END-PERFORM\n    CLOSE I\n    GOBACK.\n', env='    SELECT I ASSIGN TO "orders.txt"\n        ORGANIZATION LINE SEQUENTIAL.\n', fs='FD I.\n01 IREC PIC X(12).\n')
def o309(debug): return P('TAKE-ORDER', '01 OPENED PIC 9 VALUE 0.\n01 OL.\n   05 ONO PIC 9(3).\n   05 FILLER PIC X VALUE ":".\n   05 ONAME PIC X(8).\n', '    IF OPENED = 0\n        OPEN OUTPUT O MOVE 1 TO OPENED\n    END-IF\n    IF L = "END" CLOSE O GOBACK END-IF\n    CALL "NEXT-NO" RETURNING ONO\n    MOVE L TO ONAME\n    WRITE OREC FROM OL\nD    WRITE OREC FROM "trace"\n    GOBACK.\n', link='01 L PIC X(8).\n', using=' USING L', env='    SELECT O ASSIGN TO "orders.txt"\n        ORGANIZATION LINE SEQUENTIAL.\n', fs='FD O.\n01 OREC PIC X(12).\n', debug=debug,
    inner=P('NEXT-NO', '01 N PIC 9(3) VALUE 100.\n', '    ADD 1 TO N\n    MOVE N TO R\n    GOBACK.\n', link='01 R PIC 9(3).\n', using=' RETURNING R'))
A309, T309 = '[101:apple   ]\n', '[trace       ]\n'; B309 = '[102:pear    ]\n'
UX = {'unix-mf.toml': "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n"}
MU = MF + ' --rules unix-mf.toml'
S309 = {'M.cbl': F(M309), 'ORDERS.cbl': F(o309(True))}; S309P = {'M.cbl': F(M309), 'ORDERS.cbl': F(o309(False))}
G309 = ['M//#4 > TAKE-ORDER', 'M//#5 > TAKE-ORDER', 'M//#6 > TAKE-ORDER', 'TAKE-ORDER//#7 > TAKE-ORDER/NEXT-NO']
case('309-debug', S309, MU, files=UX, exp=ok(A309 + T309 + B309 + T309), ways='rcJKLGF', K=ok(), L=clean, F=ok(), G=graph(*G309, statements={'WRITE OREC': 2}))
case('309-plain', S309P, MU, files=UX, exp=ok(A309 + B309), ways='rcJKLG', K=ok(), L=clean, G=graph(*G309, statements={'WRITE OREC': 1}))
# ---- 310 graph --base: only the clause of the outer program changes; a file is added which a CALL names by its file name
case('310-clause', S309P, after={'ORDERS.cbl': F(o309(True))}, ways='I', I=dict(told('SAME AS WHOLE'), calls=G309, analyzed=['src/ORDERS.cbl']))
case('310-file', {'M.cbl': F(M309)}, after={'ORDERS.cbl': F(o309(True))}, ways='I', I=dict(told('SAME AS WHOLE'), calls=G309, analyzed=['src/ORDERS.cbl']))
# ---- 311 CHAIN and names of files
O311 = P('TAKE-ORDER', '01 N PIC 9 VALUE 0.\n', '    ADD 1 TO N\n    DISPLAY "O" N\n    GOBACK.\n')
case('311-after', {'M.cbl': F(P('M', '', '    CALL "ORDERS"\n    CALL "ORDERS"\n    CHAIN "TAKE-ORDER".\n')), 'ORDERS.cbl': F(O311)}, exp=ok('O1\nO2\nO1\n'), J=bad(CHJ), ways='rcJ')
case('311-own', {'M.cbl': F(P('M', '', '    CALL "TAKE-ORDER"\n    CHAIN "S".\n') + P('S', '', '    CALL "ORDERS"\n    GOBACK.\n')), 'ORDERS.cbl': F(O311)}, exp=ok('O1\nO1\n'), J=bad(CHJ), ways='rcJ')
CF = 'not supported: CHAIN of ORDERS, the file name of the program TAKE-ORDER, is not yet executed, though the name can be that of its file (HRLHLHPDF806); write the name of its PROGRAM-ID paragraph'
EXC = ' ON EXCEPTION\n        DISPLAY "none" END-CHAIN\n    DISPLAY "END"\n    GOBACK.\n'
for n, e in (('', '.\n'), ('-phrase', EXC)):
    case('311-chain' + n, {'M.cbl': F(P('M', '', '    DISPLAY "M"\n    CHAIN "ORDERS"' + e)), 'ORDERS.cbl': F(O311)}, exp=bad(CF), c=bad('not supported when compiling: ' + CF[len('not supported: '):]), K=by('compile java run', CF), ways='rcJK')
    case('311-item' + n, {'M.cbl': F(P('M', '01 X PIC X(10) VALUE "ORDERS".\n', '    DISPLAY "M"\n    CHAIN X' + e)), 'ORDERS.cbl': F(O311)}, exp=bad(CF, out='M\n'), J=bad(CHJ), K=by('java', CHJ), ways='rcJK')
# ---- 312 CHAIN on a debugging line, to a program whose contained one has RETURNING; CHAIN in a contained program with RETURNING
C042 = P('C', '', '    MOVE 42 TO R\n    GOBACK.\n', link='01 R PIC 9(3).\n', using=' RETURNING R')
S312 = P('S', '01 A PIC 9(3).\n', '    CALL "C" RETURNING A\n    DISPLAY "S " A\n    GOBACK.\n', inner=C042)
def m312(d): return F(P('M', '', '    DISPLAY "M"\nD    CHAIN "S"\n    DISPLAY "REST"\n    GOBACK.\n', debug=d) + S312)
case('312-plain', m312(False), exp=ok('M\nREST\n'), ways='rcJK', K=ok())
case('312-debug', m312(True), exp=ok('M\nS 042\n'), J=bad(CHJ), ways='rcJK', K=by('java', CHJ))
CIN = 'not supported: CHAIN in a program inside another is not yet executed: no page tells what a contained program does by CHAIN'
case('312-inside', F(P('M', '01 A PIC 9(3).\n', '    DISPLAY "M"\n    CALL "C" RETURNING A\n    GOBACK.\n', inner=C042.replace('    GOBACK.\n', '    CHAIN "S".\n')) + S312), exp=bad(CIN), K=by('compile java run', CIN), ways='rcJK')
# ---- 313 T1223 x T1242: names in a table, chosen by a subscript with a part; the second name of one program
case('313', {'M.cbl': F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 PN PIC X(10) OCCURS 3.\n', '    MOVE "ORDERS" TO PN(1) MOVE "TAKE-ORDER" TO PN(2)\n    CALL PN(' + N(3) + ')\n    CANCEL PN(' + N(3) + ')\n    CALL PN(' + N(1) + ')\n    CALL PN(' + N(3) + ')\n    GOBACK.\n')), 'ORDERS.cbl': F(O311)}, exp=bad('CALL of ORDERS, the file name of the program TAKE-ORDER, which this run has under its own name: what two names for one file give', out='O1\nO1\n'), ways='rcJK', K=ok())
# ---- 314 T1223 x T1213: a CALL by the name of the file on a debugging line: arguments and graph
def c314(d, n=5, own=False): return {'M.cbl': F(P('M', f'01 A PIC X({n}) VALUE "ab".\n', '    DISPLAY "M"\nD    CALL "ORDERS" USING A\n    GOBACK.\n', debug=d)), 'ORDERS.cbl': F(P('TAKE-ORDER', '', '    DISPLAY L\n    GOBACK.\n', link='01 L PIC X(5).\n', using=' USING L'))}
case('314-plain', c314(False), exp=ok('M\n'), ways='rcJKkG', K=ok(), k=ok(no='TAKE-ORDER uses'), G=told(no='CALLS'))
SH = 'TAKE-ORDER uses 5 bytes of L, but A has only 2 bytes'
case('314-debug', c314(True), exp=ok('M\nab   \n'), ways='rcJKkG', K=ok(), k=ok(no=SH), G=told('program:TAKE-ORDER'))
case('314-short', c314(True, 2), ways='k', k=bad(SH)); case('314-short-plain', c314(False, 2), exp=ok('M\n'), ways='rcJk', k=ok(no=SH))
# ---- 315 T1223 x T1203: a contained program with the name of a file; from another program of the source the file is found
case('315', {'M.cbl': F(P('M', '01 A PIC 9(3).\n', '    CALL "ORDERS" RETURNING A\n    DISPLAY "inner " A\n    CALL "M2"\n    GOBACK.\n', inner=C042.replace('PROGRAM-ID. C.', 'PROGRAM-ID. ORDERS.').replace('PROGRAM C.', 'PROGRAM ORDERS.')) + P('M2', '', '    CALL "ORDERS"\n    GOBACK.\n')), 'ORDERS.cbl': F(O311)}, exp=ok('inner 042\nO1\n'), ways='rcJKLG', K=ok(), L=clean, G=graph('M//#1 > M/ORDERS', 'M//#3 > M2', 'M2//#1 > TAKE-ORDER'))
# ---- 316 T1223 x T1203 with CASE: the letters of the file count, those of a contained program do not
def c316(cs):
    h = '$SET CASE\n' if cs else ''
    return {'M.cbl': F(P('M', '', '    CALL "orders" ON EXCEPTION DISPLAY "none" END-CALL\n    GOBACK.\n', head=h)), 'orders.cbl': F(P('TAKE-ORDER', '01 A PIC 9(3).\n', '    CALL "NEXT-NO" RETURNING A\n    DISPLAY A\n    GOBACK.\n', head=h, inner=C042.replace('PROGRAM-ID. C.', 'PROGRAM-ID. "next-no".').replace('PROGRAM C.', 'PROGRAM "next-no".')))}
case('316-case', c316(True), exp=ok('042\n'), ways='rcJK', K=ok()); case('316-nocase', c316(False), exp=ok('none\n'), ways='rcJK', K=ok())
# ---- 317 T1223 x T1254: an EXTERNAL file, written FROM in the program found by its file name
FE = 'FD F IS EXTERNAL.\n01 R PIC 9(5).\n'
case('317', {'M.cbl': F(P('M', '', '    OPEN OUTPUT F\n    CALL "ORDERS"\n    CLOSE F\n    OPEN INPUT F\n    READ F\n    DISPLAY R\n    READ F\n    DISPLAY R\n    CLOSE F\n    GOBACK.\n', env=SEL, fs=FE)), 'ORDERS.cbl': F(P('TAKE-ORDER', '01 A PIC S9(3)V99 COMP-3 VALUE 12.34.\n01 X PIC X(3) VALUE "007".\n', '    WRITE R FROM A\n    WRITE R FROM X\n    GOBACK.\n', env=SEL, fs=FE))}, exp=ok('00012\n00007\n', files={'f.dat': '0001200007'}), ways='rcJ')
# ---- 318 DL/I: the hold goes through a CALL by the name of a file and into a contained program with RETURNING
SHOP = open(__file__.rsplit('/', 1)[0] + '/shop.toml').read()
PCB = '01 SHOP-PCB.\n   05 FILLER PIC X(10).\n   05 STAT PIC XX.\n   05 FILLER PIC X(24).\n'
ONE = "        'CUST    (CUSTNO  = 001)'\n"
M318 = P('M', "01 GHU PIC X(4) VALUE 'GHU'.\n01 GU PIC X(4) VALUE 'GU'.\n01 REPL PIC X(4) VALUE 'REPL'.\n01 SEGM PIC X(12) VALUE SPACES.\n01 ST PIC XX.\n", "    CALL 'CBLTDLI' USING GHU SHOP-PCB SEGM\n" + ONE + "    DISPLAY '[' STAT '] ' SEGM(1:6)\n    CALL 'HOLDS' USING SHOP-PCB\n    DISPLAY '[' STAT ']'\n    MOVE '001YYY' TO SEGM\n    CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM\n    DISPLAY '[' STAT ']'\n    MOVE SPACES TO SEGM\n    CALL 'CBLTDLI' USING GHU SHOP-PCB SEGM\n" + ONE + "    DISPLAY '[' STAT '] ' SEGM(1:6)\n    CALL 'DEL' USING SHOP-PCB SEGM RETURNING ST\n    DISPLAY '[' ST ']'\n    CALL 'CBLTDLI' USING GU SHOP-PCB SEGM\n" + ONE + "    DISPLAY '[' STAT ']'\n    GOBACK.\n", link=PCB, using=' USING SHOP-PCB',
    inner=P('DEL', "01 DLET PIC X(4) VALUE 'DLET'.\n", "    CALL 'CBLTDLI' USING DLET SHOP-PCB SEGM\n    MOVE STAT TO ST\n    GOBACK.\n", link=PCB + '01 SEGM PIC X(12).\n01 ST PIC XX.\n', using=' USING SHOP-PCB SEGM RETURNING ST'))
H318 = P('UPD', "01 REPL PIC X(4) VALUE 'REPL'.\n01 SEGM PIC X(12) VALUE '001XXX'.\n", "    CALL 'CBLTDLI' USING REPL SHOP-PCB SEGM\n    GOBACK.\n", link=PCB, using=' USING SHOP-PCB')
case('318', {'M.cbl': F(M318), 'HOLDS.cbl': F(H318)}, exp=ok('[  ] 001AAA\n[  ]\n[  ]\n[  ] 001YYY\n[  ]\n[GE]\n'), J=bad('not supported in Java: passing on SHOP-PCB, a formal parameter which can be omitted here'), toml=SHOP, ways='rcJ')
# ---- 319 CICS: long names of queues in elements whose subscript has a part; a command on debugging lines
CI = 'format = 1\n[cics]\ntransaction = "TR01"\nterminal = "T001"\nts = []\n'
def c319(d): return F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 QN PIC X(16) OCCURS 3.\n   05 T PIC X(5) OCCURS 3.\n01 REC PIC X(5).\n01 L PIC S9(4) COMP VALUE 5.\n01 I PIC 9.\n', '    COMPUTE I = ' + N(3) + '\n    MOVE "ORDERS-OF-TODAY1" TO QN(1) MOVE "one" TO T(1)\n    MOVE "ORDERS-OF-TODAY2" TO QN(2) MOVE "two" TO T(2)\n    EXEC CICS WRITEQ TS QNAME(QN(I))\n        FROM(T(I)) LENGTH(L) END-EXEC\n    COMPUTE I = ' + N(1) + '\n    EXEC CICS WRITEQ TS QNAME(QN(I))\n        FROM(T(I)) LENGTH(L) END-EXEC\n    DISPLAY "[" EIBRSRCE "]"\nD    EXEC CICS WRITEQ TS QNAME("TRACE")\nD        FROM(P) LENGTH(3)\nD    END-EXEC\n    EXEC CICS READQ TS QNAME(QN(1)) INTO(REC) LENGTH(L)\n        ITEM(1) END-EXEC\n    DISPLAY REC\n    EXEC CICS RETURN END-EXEC.\n', debug=d))
WQ = "EXEC CICS WRITEQ TS QUEUE('ORDERS-OF-TODAY{}') FROM('{}')\n"
for d, n in ((True, 'debug'), (False, 'plain')): case('319-' + n, c319(d), MF + ' --preprocess', exp=ok(WQ.format(1, 'one  ') + WQ.format(2, 'two  ') + '[ORDERS-O]\n' + ("EXEC CICS WRITEQ TS QUEUE('TRACE') FROM('231')\n" if d else '') + 'one  \n'), J=bad(CICSJ), toml=CI, ways='rcJKLG', K=by('java', CICSJ), G=graph(statements={'WRITEQ': 3 if d else 2}), L=clean)
# ---- 320 a generic browse whose RIDFLD a contained program with RETURNING gives, and one found by its file name
B320 = P('M', '01 REC PIC X(5).\n01 K PIC X(2) VALUE "A1".\n', "    EXEC CICS STARTBR FILE('CUST') RIDFLD(K)\n        GENERIC KEYLENGTH(1) GTEQ END-EXEC\n    PERFORM NX\n    CALL \"SAME\" RETURNING K\n    PERFORM NX\n    CALL \"KEYS\" USING K\n    EXEC CICS RESETBR FILE('CUST') RIDFLD(K)\n        GENERIC KEYLENGTH(1) GTEQ END-EXEC\n    PERFORM NX\n    EXEC CICS ENDBR FILE('CUST') END-EXEC\n    EXEC CICS RETURN END-EXEC.\nNX.\n    EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)\n        END-EXEC\n    DISPLAY REC.\n", inner=P('SAME', '', '    MOVE "A " TO R\n    GOBACK.\n', link='01 R PIC X(2).\n', using=' RETURNING R'))
case('320', {'M.cbl': F(B320), 'KEYS.cbl': F(P('NEXT-KEY', '', '    MOVE "C " TO K\n    GOBACK.\n', link='01 K PIC X(2).\n', using=' USING K'))}, MF + ' --preprocess', exp=ok('A1aaa\nA2bbb\nC1eee\n'), J=bad(CICSJ), toml=CI + '[[cics.files]]\nname = "CUST"\nkey = { start = 1, length = 2 }\nrecord-length = 5\nrecords = ["A1aaa", "A2bbb", "C1eee"]\n', ways='rcJ')
# ---- 321 T1213 x T1242: a statement over two debugging lines; the finding of check is there only with the clause
def c321(d): return F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 T PIC 9(3) OCCURS 3 VALUE 7.\n01 AA PIC A(3).\n01 AX PIC X(3).\n', '    DISPLAY "M"\nD    MOVE T(FUNCTION NUMVAL(\nD        P(1:1))) TO AX\nD    DISPLAY AX\nD    MOVE T(' + N(1) + ') TO AA\n    GOBACK.\n', debug=d))
AAB = 'is numeric, so it cannot be moved to AA, which is alphabetic'
case('321-plain', c321(False), exp=ok('M\n'), ways='rcJkL', k=ok(no=AAB), L=told(no=AAB)); case('321-debug', c321(True), exp=bad(AAB), ways='rcJkL', k=bad(AAB), L=told(AAB))
case('321-x', c321(True).replace('PIC A(3)', 'PIC X(3)'), exp=ok('M\n007\n'), ways='rcJkL', k=ok(), L=told(no=AAB))
# ---- 322 GnuCOBOL: the clause goes on to the end of the file; counters below zero on debugging lines, in a contained and a later program
S322 = P('M', '01 N PIC 9(4) COMP-5 VALUE 0.\n01 K PIC 9(4) COMP-5 VALUE 0.\n01 X PIC X(2) COMP-5 VALUE 0.\n', 'D    SUBTRACT 1 FROM N\n    DISPLAY N\n    CALL "C" USING K X\n    DISPLAY K " " X\n    CALL "N2"\n    STOP RUN.\n', debug=True, inner=P('C', '01 I PIC 99 VALUE 0.\n01 J PIC 9(4) COMP-5.\n', 'D    SUBTRACT 2 FROM K\nD    ADD -3 TO X\n    PERFORM VARYING J FROM 3 BY -1 UNTIL J > 3\n        ADD 1 TO I\n    END-PERFORM\nD    DISPLAY "I" I " " J\n    GOBACK.\n', link='01 K PIC 9(4) COMP-5.\n01 X PIC X(2) COMP-5.\n', using=' USING K X')) + P('N2', '01 N PIC 9(4) COMP VALUE 0.\n', 'D    SUBTRACT 1 FROM N\n    DISPLAY "N2 " N\n    GOBACK.\n')
case('322', F(S322), GC, exp=ok('65535\nI04 65535\n65534 65533\nN2 0001\n'), L=clean, ways='rcJKLGB', K=ok(), G=graph('M//#3 > M/C', 'M//#5 > N2', statements={'SUBTRACT': 3}))
# ---- 323 T1242 x T1254: elements after FROM
def c323(e, stop='GOBACK'): return F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 T OCCURS 3.\n      10 TX PIC X(4).\n      10 TA PIC A(4).\n      10 TC PIC S9(3)V99 COMP-3.\n', '    MOVE "0042" TO TX(2) MOVE 12.34 TO TC(3)\n    MOVE "0007" TO TX(1) MOVE "abcd" TO TA(2)\n    OPEN OUTPUT F\n' + e + '    CLOSE F\n    OPEN I-O F\n    READ F\n    REWRITE R FROM TX(' + N(3) + ')\n    CLOSE F\n    OPEN INPUT F\n    READ F\n    DISPLAY R\n    READ F\n    DISPLAY R\n    CLOSE F\n    ' + stop + '.\n', env=SEL, fs='FD F.\n01 R PIC 9(4).\n'))
WX, WC, WA = ('    WRITE R FROM ' + t + '(' + N(i) + ')\n' for t, i in (('TX', 1), ('TC', 2), ('TA', 1)))
AL = 'is alphabetic, so it cannot be moved to R, which is numeric: WRITE FROM moves it as MOVE does'
for o, n in ((MF, 'MF'), (IBM, 'IBM'), (GC, 'GC')):
    case('323-' + n, c323(WX + WC), o, exp=ok('0007\n0012\n'), ways='rcJK' + ('B' if n == 'GC' else ''), K=ok()); case(f'323-{n}-alpha', c323(WX + WA), o, exp=bad(AL), ways='rcJk' + ('B' if n == 'GC' else ''), k=bad(AL), B=bad())
# ---- 324 with TRUNC"ACU": an element to a COMP-5 record; the item of RETURNING of a contained program as the operand
case('324', F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 T PIC S9(9) OCCURS 3 VALUE 1234567.\n01 A PIC S9(9) COMP-5.\n01 E PIC -(9)9.\n', '    OPEN OUTPUT F\n    WRITE R FROM T(' + N(1) + ')\n    CALL "C" RETURNING A\n    WRITE R FROM A\n    CLOSE F\n    OPEN INPUT F\n    READ F\n    MOVE R TO E DISPLAY E\n    READ F\n    MOVE R TO E DISPLAY E\n    CLOSE F\n    GOBACK.\n', head='$SET TRUNC"ACU"\n', env=SEL, fs='FD F.\n01 R PIC S9(5) COMP-5.\n', inner=P('C', '', '    MOVE -7654321 TO R2\n    GOBACK.\n', link='01 R2 PIC S9(9) COMP-5.\n', using=' RETURNING R2'))), exp=ok('     34567\n    -54321\n'), ways='rcJK', K=ok())
# ---- 325 GnuCOBOL: T1242 x T1253/T1270: elements which are COMP-5
X1 = 'X(' + N(1) + ')'
case('325', F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 T PIC 9(4) COMP-5 OCCURS 3 VALUE 0.\n   05 X PIC X(2) COMP-5 OCCURS 3 VALUE 0.\n01 C PIC 99 VALUE 0.\n', '    SUBTRACT 1 FROM T(' + N(1) + ')\n    DISPLAY T(1) " " T(2)\n    MOVE 65 TO ' + X1 + '\n    ADD 1 TO ' + X1 + '\n    DISPLAY ' + X1 + '\n    DISPLAY X(2)(1:1)\n    SUBTRACT 70 FROM ' + X1 + '\n    DISPLAY X(2)\n    MOVE 3 TO ' + X1 + '\n    PERFORM ' + X1 + ' TIMES\n        ADD 1 TO C\n    END-PERFORM\n    DISPLAY C\n    STOP RUN.\n')), GC, exp=ok('00000 65535\n00066\nB\n65532\n03\n'), ways='rcJKB', K=ok())
# ---- 326 GnuCOBOL: T1254 x T1253/T1270: WRITE, REWRITE and RELEASE FROM to and from COMP-5
RD = '    OPEN INPUT F\n    PERFORM {} TIMES\n        READ F\n        DISPLAY R\n    END-PERFORM\n    CLOSE F\n'
case('326-to', F(P('M', '01 N PIC 9(4) COMP-5 VALUE 300.\n01 A PIC X(3) VALUE "012".\n', '    OPEN OUTPUT F\n    WRITE R FROM 65\n    WRITE R FROM N\n    WRITE R FROM A\n    WRITE R FROM ZERO\n    CLOSE F\n    OPEN I-O F\n    READ F\n    REWRITE R FROM 66\n    CLOSE F\n' + RD.format(4) + '    STOP RUN.\n', env='    SELECT F ASSIGN TO "f.dat" ORGANIZATION SEQUENTIAL.\n', fs='FD F.\n01 R PIC X(2) COMP-5.\n')), GC, exp=ok('00066\n00300\n00012\n00000\n', files={'f.dat': 'B\0,\x01\x0c\0\0\0'}), ways='rcJKB', K=ok())
N327 = '01 N PIC 9(4) COMP-5 VALUE 0.\n01 X PIC X(2) COMP-5 VALUE 0.\n01 G PIC 9(4) COMP VALUE 0.\n'
B327 = '    SUBTRACT 1 FROM N\n    SUBTRACT 1 FROM X\n    PERFORM VARYING G FROM 1 BY 5000 UNTIL G > 9998\n        CONTINUE\n    END-PERFORM\n    OPEN OUTPUT F\n    WRITE R FROM N\n    WRITE R FROM X\n    WRITE R FROM G\n    WRITE S FROM N\n    WRITE S FROM X\n    CLOSE F\n' + RD.format(5).replace('DISPLAY R', 'DISPLAY "[" S "]"') + '    STOP RUN.\n'
S327 = F(P('M', N327, B327, env='    SELECT F ASSIGN TO "f.dat" ORGANIZATION SEQUENTIAL.\n', fs='FD F.\n01 R PIC 9(6).\n01 S PIC X(6).\n'))
for n, r_ in (('GC', ''), ('mf', ',GC+MF'), ('ibm', ',GC+IBM'), ('bs2000', ',GC+BS2000')): case('327-' + n, S327, GC + (' --rules GC' + r_ if r_ else ''), exp=ok('[065535]\n[065535]\n[010001]\n[5535  ]\n[5535  ]\n'), ways='rcJB', J=bad('by the rule run.binary = "bytes"') if n in ('mf', 'ibm') else ok('[065535]\n[065535]\n[010001]\n[5535  ]\n[5535  ]\n'), env={'STD': 'default' if n == 'GC' else n}, note='the same as cobc with that -std')
case('328-release', F(P('M', '01 N PIC 9(4) COMP-5 VALUE 0.\n01 E PIC X VALUE "N".\n', '    SORT W ON ASCENDING KEY K\n        INPUT PROCEDURE IP OUTPUT PROCEDURE OP\n    STOP RUN.\nIP.\n    SUBTRACT 1 FROM N\n    RELEASE WR FROM N\n    RELEASE WR FROM 7\n    MOVE 300 TO N\n    RELEASE WR FROM N.\nOP.\n    PERFORM 3 TIMES\n        RETURN W AT END MOVE "Y" TO E END-RETURN\n        DISPLAY K\n    END-PERFORM.\n', env='    SELECT W ASSIGN TO "w.tmp".\n', fs='SD W.\n01 WR.\n   05 K PIC X(2) COMP-5.\n').replace('RELEASE WR FROM', 'RELEASE WR FROM')), GC, exp=ok('00300\n08247\n65535\n'), ways='rcJB', note='WR is a group: its bytes; as cobc')
# ---- 329 Micro Focus: T1254 x the external floating-point item of 306, and ANY LENGTH
case('329-float', F(P('M', '01 D PIC 9(3)V99 VALUE 250.\n01 SH PIC 9(5)V9(3).\n', '    OPEN OUTPUT F\n    WRITE R FROM 12.5\n    WRITE R FROM D\n    CLOSE F\n    OPEN INPUT F\n    PERFORM 2 TIMES\n        READ F INTO SH\n        DISPLAY R " " SH\n    END-PERFORM\n    OPEN OUTPUT O\n    WRITE Q FROM R\n    CLOSE O F\n    GOBACK.\n', env=SEL + '    SELECT O ASSIGN TO "o.dat".\n', fs='FD F.\n01 R PIC +9.9(3)E+99.\nFD O.\n01 Q PIC 9(5)V9(3).\n')), exp=ok('+1.250E+01 00012500\n+2.500E+02 00250000\n', files={'o.dat': '00250000'}), ways='rcJK', K=ok())
case('329-any', F(P('M', '01 A PIC X(3) VALUE "abc".\n01 B PIC X(8) VALUE "12345678".\n', '    OPEN OUTPUT F\n    CALL "C" USING A\n    CALL "C" USING B\n    CLOSE F\n    OPEN INPUT F\n    CALL "D" USING B\n    DISPLAY "[" B "]"\n    CALL "D" USING A\n    DISPLAY "[" A "]"\n    CLOSE F\n    GOBACK.\n', env=SEL, fs='FD F GLOBAL.\n01 R PIC X(6).\n', inner=P('C', '', '    WRITE R FROM X\n    GOBACK.\n', link='01 X PIC X ANY LENGTH.\n', using=' USING X') + P('D', '', '    READ F INTO X\n    GOBACK.\n', link='01 X PIC X ANY LENGTH.\n', using=' USING X'))), exp=ok('[abc     ]\n[123]\n', files={'f.dat': 'abc   123456'}), J=bad(ANYJ), K=by('java', ANYJ), ways='rcJK')
# ---- 330 T1213 x T1254: WRITE FROM on a debugging line: the finding, and the record, only with the clause
def c330(d, pic='A(4)'): return F(P('M', f'01 S PIC {pic} VALUE "0123".\n01 C PIC 9 VALUE 0.\n01 E PIC X VALUE "N".\n', '    OPEN OUTPUT F\n    WRITE R FROM "0001"\nD    WRITE R FROM S\n    CLOSE F\n    OPEN INPUT F\n    PERFORM UNTIL E = "Y"\n        READ F AT END MOVE "Y" TO E\n          NOT AT END ADD 1 TO C\n        END-READ\n    END-PERFORM\n    CLOSE F\n    DISPLAY C\n    GOBACK.\n', env=SEL, fs='FD F.\n01 R PIC 9(4).\n', debug=d))
for o, n in ((MF, 'MF'), (IBM, 'IBM')):
    case(f'330-{n}-plain', c330(False), o, exp=ok('1\n'), ways='rcJk', k=ok(no=AL)); case(f'330-{n}-debug', c330(True), o, exp=bad(AL), ways='rcJk', k=bad(AL)); case(f'330-{n}-x', c330(True, 'X(4)'), o, exp=ok('2\n'), ways='rcJk', k=ok())
# ---- 331 a site of COBOL Server 2.3J: release, directives from outside, Shift_JIS, the batch of 309
JP = {n: t.replace('"apple"', '"りんご"').replace('"pear"', '"梨"').encode('cp932') for n, t in {'M.cbl': M309, 'ORDERS.cbl': o309(True)}.items()}
JP = {n: F(t.decode('cp932')).encode('cp932') for n, t in JP.items()}
SITE = '--dialect MF:VC-2.3-U2 --encoding Shift_JIS --directives {}'
case('331', JP, SITE.format('NOTRUNC') + ' --rules unix-mf.toml', files=UX, exp=ok(None, files={'orders.txt': '101:りんご\ntrace\n102:梨\ntrace\n'.encode('cp932').decode('latin1')}), ways='rcJKL', K=ok(), L=dict(clean, ok=True))
case('331-acu', {'M.cbl': F(M305), 'ORDERS.cbl': F(O305)}, '--dialect MF:VC-2.3-U2 --directives TRUNC"ANSI"', exp=ok('M 3 -01\nO1 -13\nO2 -13\nO1 -13\nM 3 -01\n'), ways='rcJ')
# ---- 340 T1223 x ANY LENGTH: an outermost program with such a parameter, called by the name of its file (from 5.0 on: HRLHLHPDF403)
case('340', {'M.cbl': F(P('M', '01 A PIC X(7) VALUE "1234567".\n', '    CALL "COUNTS" USING A\n    CALL "COUNTS" USING BY CONTENT "abc"\n    GOBACK.\n')), 'COUNTS.cbl': F(P('HOW-MANY', '01 K PIC 9(4).\n', '    MOVE FUNCTION LENGTH(X) TO K\n    DISPLAY K "[" X "]"\n    GOBACK.\n', link='01 X PIC X ANY LENGTH.\n', using=' USING X'))}, exp=ok('0007[1234567]\n0003[abc]\n'), J=bad(ANYJ), K=by('java', ANYJ), k=ok(no='problem: '), G=graph('M//#1 > HOW-MANY', 'M//#2 > HOW-MANY'), ways='rcJKkG')
# ---- 341 T1242 x CHAIN USING an element whose subscript has a part; the values are moved
case('341', F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 T PIC X(5) OCCURS 3 VALUE "no".\n   05 V PIC 9(3) OCCURS 3 VALUE 0.\n', '    MOVE "apple" TO T(2) MOVE 42 TO V(3)\n    CHAIN "S" USING T(' + N(1) + ')\n        V(' + N(2) + ').\n') + P('S', '', '    DISPLAY "[" A "] " B\n    GOBACK.\n', link='01 A PIC X(7).\n01 B PIC 9(5).\n', using=' USING A B')), exp=ok('[apple  ] 00042\n'), J=bad(CHJ), K=by('java', CHJ), ways='rcJK')
# ---- 342 T1242 x external floating point: an element as the whole item; arithmetic is refused as for F(2)
def c342(b): return F(P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 F PIC +9.9(3)E+99 OCCURS 3.\n01 SH PIC 9(5)V9(3).\n', '    MOVE 12.5 TO F(' + N(1) + ')\n' + b + '    GOBACK.\n'))
case('342', c342('    MOVE F(' + N(1) + ') TO SH\n    DISPLAY F(2) " " SH\n    DISPLAY F(' + N(1) + ')(1:3)\n'), exp=ok('+1.250E+01 00012500\n+1.\n'), K=ok(), ways='rcJK')
AF = 'not yet: ADD with the external floating-point item F'
case('342-add', c342('    ADD 1 TO F(' + N(1) + ')\n'), exp=bad(AF), K=by('compile java run', AF), ways='rcJK')
case('342-plain', c342('    ADD 1 TO F(2)\n'), exp=bad(AF), K=by('compile java run', AF), ways='rcJK')
