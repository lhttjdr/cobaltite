import os, re
from ways import case, ok, bad
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def P(name, ws='', proc='', link='', using='', env='', files='', stop='STOP RUN.', end=True, head=''):
    return (f"{head}IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\n" + (f"ENVIRONMENT DIVISION.\n{env}" if env else '') + "DATA DIVISION.\n"
        + (f"FILE SECTION.\n{files}" if files else '') + (f"WORKING-STORAGE SECTION.\n{ws}" if ws else '') + (f"LINKAGE SECTION.\n{link}" if link else '')
        + f"PROCEDURE DIVISION{' USING ' + using if using else ''}.\n{proc}\n{stop}\n" + (f"END PROGRAM {name}.\n" if end else ''))
def S(name, ws='', proc='', **k): return P(name, ws, proc, stop='GOBACK.', **k)
FLOAT = '01 A PIC +9.9(3)E+99 VALUE "+1.250E+02".\n'
ANYJ = bad('not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it')
ANYD = 'P, whose length is that of the argument (ANY LENGTH), which Cobaltite does not take yet'
CHJ = bad('not supported in Java: CHAIN is not executed yet')
TPJ = bad('opentp1 is not taken by a program translated to Java')
S1 = 'format = 1\n[opentp1]\natomic-update = true\n'
SV = S1 + '[[opentp1.services]]\ngroup = "SVGRP"\nname = "GREET"\nanswer = "HELLO"\n'
RPC = '''01 A.
 02 C PIC X(8) VALUE "OPEN".
 02 R PIC X(5).
 02 FILLER PIC X(3).
 02 D PIC S9(9) COMP VALUE 0.
 02 E PIC S9(9) COMP VALUE 0.
 02 SVC PIC X(32) VALUE "GREET".
 02 GRP PIC X(32) VALUE "SVGRP".
'''
INOUT = '01 RIN.\n 02 IN-LEN PIC S9(9) COMP VALUE 5.\n 02 IN-DATA PIC X(20) VALUE "WORLD".\n01 ROUT.\n 02 OUT-LEN PIC S9(9) COMP VALUE 10.\n 02 OUT-DATA PIC X(10) VALUE SPACES.\n'
TRN = '01 TR.\n 02 TC PIC X(8) VALUE "BEGIN".\n 02 TS PIC X(5) VALUE SPACES.\n 02 FILLER PIC X VALUE SPACES.\n 02 TD PIC S9(4) COMP VALUE ZERO.\n'
OPEN = 'CALL "CBLDCRPC" USING A\nDISPLAY R\n'
CLOSE = 'MOVE "CLOSE" TO C\nCALL "CBLDCRPC" USING A\nDISPLAY R\n'
def rules(name): return open(f'{ROOT}/apps/cobaltite-cli/tests/{name}').read()
HRULES = rules('hitachi-rules.toml')
BIG = 'format = 1\nname = "big"\nextends = ["HITACHI64"]\n[run]\nbinary-byte-order = "big-endian"\n'
def guide(page, start):
    """The code blocks of a guide page after a text."""
    t = open(f'{ROOT}/docs/using/{page}').read(); t = t[t.index(start):]
    return re.findall(r'```(\w+)\n(.*?)```', t, re.S)

# ---- 261 OpenTP1 and Hitachi
src = P('M', RPC, OPEN + CLOSE)
case('261a', src, exp=ok('00000\n00000\n'), J=TPJ, toml=S1, ways='rcJK', note='MF')
case('261a2', src, exp=ok('00000\n00000\n'), J=TPJ, toml='format = 1\n[opentp1]\ndam = []\n', ways='rcJ', note='MF, dam = []')
for d in ('HITACHI', 'HITACHI64'):
    case(f'261b-{d}', src, f'--dialect {d}', exp=bad('run.program-names'), toml=S1, ways='rcJK', note='the guides say that OpenTP1 calls are refused for Hitachi')
    case(f'261c-{d}', src, f'--dialect {d} --rules big.toml', exp=bad('run.program-names'), toml=S1, files={'big.toml': BIG.replace('HITACHI64', d)}, ways='rcJ', note='with the byte order of COMP given')
# ---- 262 CHAIN with OpenTP1
SS = S('S', proc='DISPLAY "S"')
noch = bad('not supported: CHAIN in a run with [opentp1] is not yet executed: no page tells what CHAIN does with the open RPC, transaction and files of the OpenTP1 process', out='')
case('262a', P('M', RPC, OPEN + 'CHAIN "S"') + SS, exp=noch, J=bad(), toml=S1, ways='rcJK', note='CHAIN after OPEN')
case('262b', P('M', RPC + TRN, OPEN + 'CALL "CBLDCTRN" USING TR\nDISPLAY TS\nCHAIN "S"') + SS, exp=noch, J=bad(), toml=S1, ways='rcJ', note='CHAIN in a transaction')
case('262c', P('S', proc='DISPLAY "S"\nCHAIN "M"') + S('M', RPC, OPEN + CLOSE), exp=noch, J=bad(), toml=S1, ways='rcJ', note='the target uses OpenTP1')
# ---- 264 CHAIN to ANY LENGTH
X3 = '01 X PIC X(3) VALUE "abc".\n01 Y PIC X(3) VALUE "def".\n'
no_len = bad('not supported: CHAIN cannot give a value to parameter P of S, whose kind and fixed length are not known (HRLHLHPDF620S007, HRLHLHPDF40F)', out='')
case('264a', P('M', X3, 'CHAIN "S" USING X') + S('S', proc='DISPLAY "in " P', link='01 P PIC X ANY LENGTH.\n', using='P'), exp=no_len, J=CHJ, ways='rcJK')
case('264b', P('M', X3, 'CHAIN "S" USING X Y') + S('S', proc='DISPLAY "in " P', link='01 Q PIC X(3).\n01 P PIC X ANY LENGTH.\n', using='Q P'), exp=no_len, J=CHJ, ways='rcJK')
# ---- 265 INSPECT TALLYING with overlapping ANY LENGTH arguments
W = '01 T PIC X(8) VALUE "12131441".\n01 N1 PIC 9 VALUE 0.\n01 N1X REDEFINES N1 PIC X.\n01 N2 PIC 9 VALUE 0.\n01 Z PIC X VALUE "4".\n'
L = '01 P PIC X ANY LENGTH.\n01 Q PIC X ANY LENGTH.\n01 C PIC 9.\n01 D PIC 9.\n'
SH = 'not supported: INSPECT with Q and C, which share storage, as the manual calls the result undefined'
one = lambda q: P('M', W, f'CALL "S" USING T {q} N1 N2\nDISPLAY "after " N1 N2') + S('S', proc='INSPECT P TALLYING C FOR ALL Q\nDISPLAY C D', link=L, using='P Q C D')
two = lambda q: P('M', W, f'CALL "S" USING T {q} N1 N2\nDISPLAY "after " N1 N2') + S('S', proc='INSPECT P TALLYING C FOR ALL "1" D FOR ALL Q\nDISPLAY C D', link=L, using='P Q C D')
case('265a', one('N1X'), exp=bad(SH), J=ANYJ, ways='rcJKLG', note='same phrase')
case('265a-ung', one('N1X'), '--dialect MF --unspecified URR061=unguaranteed', exp=ok('00\nafter 00\n', err='URR061'), J=ANYJ)
case('265b', two('N1X'), exp=bad(SH), J=ANYJ, ways='rcJKLG', note='counter of another phrase')
case('265b-ung', two('N1X'), '--dialect MF --unspecified URR061=unguaranteed', exp=ok('40\nafter 40\n', err='URR061'), J=ANYJ)
case('265c', two('Z'), exp=ok('42\nafter 42\n', no='URR061'), J=ANYJ, ways='rcJKLG', note='distinct arguments')
# ---- 266 CHAIN USING external float
def ch(ws, item, pic): return P('M', ws, f'DISPLAY "M"\nCHAIN "S" USING {item}') + S('S', proc='DISPLAY "[" P "]"', link=f'01 P PIC {pic}.\n', using='P')
case('266a', ch(FLOAT, 'A', '9(4)'), exp=ok('M\n[0125]\n'), J=CHJ, ways='rcJK')
case('266b', ch('01 X PIC X(10) VALUE "+1.250E+02".\n', 'X', '+9.9(3)E+99'), exp=bad('not yet: this MOVE to P, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02)', out='M\n'), J=bad(), ways='rcJK', note='refused before the run')
case('266c', ch(FLOAT, 'A', '+9.99E+99'), exp=ok('M\n[+1.25E+02]\n'), J=CHJ, ways='rcJK', note='exact')
case('266c-cut', ch(FLOAT, 'A', '+9.9E+99'), exp=bad('the last digit would be cut or rounded', out='M\n', code=3), J=CHJ, ways='rcJ', note='needs a cut')
case('266c-sign', ch(FLOAT, 'A', '-9V99E-99'), exp=ok('M\n[ 125E 02]\n'), J=CHJ, ways='rcJ', note='other signs, assumed point')
case('266d', ch(FLOAT, 'A', 'X(10)'), exp=bad('not yet: this MOVE from A, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)', out='M\n'), J=bad(), ways='rcJK', note='refused before the run')
# ---- 267, 274, 280, 282 functions with ARITHMETIC"MF"
AR = '$SET ARITHMETIC"MF"\n'
UNG = '--dialect MF --unspecified UAR012=unguaranteed'; MEAS = '--dialect MF --unspecified UAR012=measured'
def fn(f, x=''): return P('M', '01 X PIC -(5)9.9(4).\n' + x, f'COMPUTE X = FUNCTION {f}\nDISPLAY X', head=AR)
for f, v in (('LOG10(100)', '2.0000'), ('EXP10(2)', '100.0000'), ('LOG(2)', '0.6931'), ('EXP(1)', '2.7182')):
    n = f.split('(')[0]; t = f'not supported: {n}, as no page tells how many of its 39 digits are right for Micro Focus'
    case(f'267-{n}', fn(f), exp=bad([t, 'UAR012']), ways='rcJKG')
    case(f'267-{n}-measured', fn(f), MEAS, exp=bad([t, 'UAR012']))
    case(f'267-{n}-ung', fn(f), UNG, exp=ok(v.rjust(11) + '\n', err=['UAR012', '39-digits']), ways='rcJK')
case('267-LOG10X', P('M', '01 LOG10X PIC 9 VALUE 7.\n01 EXP1 PIC 9 VALUE 8.\n', 'DISPLAY LOG10X EXP1', head=AR), exp=ok('78\n'), note='LOG10X is an item')
sq = 'not yet: FUNCTION {} with the external floating-point item A'
for o, n in (('--dialect MF', ''), (UNG, '-ung')):
    case('274a' + n, fn('SQRT(A)', FLOAT), o, exp=bad(sq.format('SQRT'), no='UAR012'), ways='rcJK')
    case('274b' + n, fn('MEAN(1 2 A)', FLOAT), o, exp=bad(sq.format('MEAN'), no='UAR012'), ways='rcJK')
    case('274d' + n, P('M', FLOAT + '01 N PIC 9(5) VALUE 1.\n', 'ADD A TO N\nDISPLAY N', head=AR), o, exp=bad(['not yet:', 'external floating-point item A'], no='UAR012'), ways='rcJK')
SIN = 'not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet'
SQRT = 'not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus'
case('274c', fn('SQRT(2)'), exp=bad(SQRT), ways='rcJK'); case('274c-ung', fn('SQRT(2)'), UNG, exp=ok('     1.4142\n', err=['UAR012', '39-digits']), ways='rcJK')
case('274c-sin', fn('SIN(1)'), UNG, exp=bad(SIN), ways='rcJK'); case('274c-mean', fn('MEAN(1 2 4)'), exp=ok('     2.3333\n', no='UAR012'))
for f in ('MEAN(1 2 4)', 'SQRT(2)', 'SIN(1)', 'MAX(1 2)'):
    n = f.split('(')[0]; plain = fn(f).replace(AR, '')
    for d in ('HITACHI', 'HITACHI64'):
        case(f'280-{n}-{d}', plain, f'--dialect {d}', exp=bad('run.arithmetic', no='UAR012'), ways='rcJK' if d == 'HITACHI' else 'r')
        if d == 'HITACHI': case(f'280-{n}-{d}-ung', plain, f'--dialect {d} --unspecified UAR012=unguaranteed', exp=bad('run.arithmetic'), ways='r')
case('280-MF-max', fn('MAX(1 2)'), exp=ok('     2.0000\n'))
CO = 'COMPUTE X = FUNCTION SQRT(2)\nDISPLAY X\n'; CI = 'CHAIN "M"\n'; XX = '01 X PIC -(5)9.9(4).\n'
self_ = 'CHAIN of M: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)'
for n, body in (('fn-first', CO + CI), ('chain-first', 'IF X = "a" ' + CI + 'END-IF\n' + CO)):
    s = P('M', '01 X PIC -(5)9.9(4).\n01 K PIC 9 VALUE 0.\n', body.replace('X = "a"', 'K = 1'), head=AR)
    case(f'282a-{n}', s, exp=bad(SQRT, no='CHAIN of M'), J=bad(), ways='rcJKk', k=ok(no=['UAR012', 'CHAIN of M']))
    case(f'282a-{n}-ung', s, UNG, exp=bad([self_, 'UAR012']), J=bad(), ways='rcJKk', K=dict(bad([self_, 'UAR012'])), k=ok(no=['UAR012', 'CHAIN of M']))
G2 = '01 T TYPEDEF PIC X CONSTANT VALUE "Q".\n01 G2.\n 05 V0 PIC X.\n 05 V1 REDEFINES V0 USAGE T.\n'
D914 = 'V0 cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change'
case('282b', {'M.cbl': P('M', proc='CHAIN "S"'), 'S.cbl': S('S', G2, 'INITIALIZE G2\nDISPLAY "S"')}, exp=bad(D914), J=bad([D914, 'not supported in Java: CHAIN is not executed yet']), ways='rcJK', K=bad([D914, 'CHAIN is not executed yet']))
# ---- 268, 270, 271 OpenESQL
CA = '''01 SQLCA.
 05 SQLCAID PIC X(8).
 05 SQLCABC PIC S9(9) COMP-5.
 05 SQLCODE PIC S9(9) COMP-5.
 05 SQLERRM.
  49 SQLERRML PIC S9(4) COMP-5.
  49 SQLERRMC PIC X(70).
 05 SQLERRP PIC X(8).
 05 SQLERRD PIC S9(9) COMP-5 OCCURS 6.
 05 SQLWARN.
  10 SQLWARN0 PIC X.
  10 SQLWARN1 PIC X.
  10 SQLWARN2 PIC X.
  10 SQLWARN3 PIC X.
  10 SQLWARN4 PIC X.
  10 SQLWARN5 PIC X.
  10 SQLWARN6 PIC X.
  10 SQLWARN7 PIC X.
 05 SQLEXT.
  10 SQLWARN8 PIC X.
  10 SQLWARN9 PIC X.
  10 SQLWARN10 PIC X.
 05 SQLSTATE PIC X(5).
'''
def q(s): return f'EXEC SQL {s} END-EXEC\n'
def ans(s, r): return f'[[sql]]\nstatement = "{s}"\n{r}\n'
SHOW = "DISPLAY SQLCODE ' ' SQLSTATE ' [' SQLWARN4 '] ' SQLERRD(3) ' ' NUM(1) NUM(2) NUM(3)\n"
WD = CA + '01 AA PIC S9(4) COMP VALUE 1.\n01 B PIC S9(4) COMP VALUE 0.\n01 NUMS.\n 05 NUM PIC S9(4) COMP OCCURS 3.\n'
E1, E2, Q1, Q2 = 'EXECSP P (:AA, :B OUT)', 'CALL P :AA, :B OUT', 'SELECT K INTO :NUM FROM T', 'SELECT K INTO :NUM FROM T2'
SQLP = P('M', WD, q(E1) + 'DISPLAY B\n' + q(Q1) + SHOW + q(E2) + 'DISPLAY B\nMOVE 0 TO NUM(1) NUM(2) NUM(3)\n' + q(Q2) + SHOW, head='$SET SQL\n')
AN = 'format = 1\n' + ans(E1, 'sqlcode = 0\nsets = { B = 7 }') + ans(E2, 'sqlcode = 0\nsets = { B = 8 }') + ans(Q1, 'rows = [[1], [2], [3], [4]]') + ans(Q2, 'rows = [[1], [2]]')
MORE = '+0007\n+0000000001 21000 [W] +0000000003 +0001+0002+0003\n+0008\n'
UQ = '--dialect MF --unspecified USQ086=unguaranteed'
case('268', SQLP, exp=bad('USQ086', out=MORE), toml=AN, ways='rcJK')
case('268-ung', SQLP, UQ, exp=ok(MORE + '+0000000000 00000 [ ] +0000000002 +0001+0002+0000\n', err='USQ086'), toml=AN)
XF = 'not yet: EXEC SQL with the external floating-point host variable {}'
FT = FLOAT + '01 FG.\n 05 FA PIC +9.9(3)E+99.\n01 FTS.\n 05 FE PIC +9.9(3)E+99 OCCURS 3.\n'
for n, st, it in (('select', 'SELECT K INTO :A FROM T', 'A'), ('execsp', 'EXECSP P (:A OUT)', 'A'), ('group', 'SELECT K INTO :FG FROM T', 'FA'), ('table', 'SELECT K INTO :FE FROM T', 'FE')):
    s = P('M', CA + FT, 'DISPLAY "before"\n' + q(st), head='$SET SQL\n'); a = 'format = 1\n' + ans(st, 'rows = [[1], [2]]')
    case(f'270-{n}', s, exp=bad(XF.format(it), no='USQ086'), toml=a, ways='rcJK', K=bad(XF.format(it)))
    case(f'270-{n}-ung', s, UQ, exp=bad(XF.format(it), no='USQ086'), toml=a)
AQ = 'not supported: P, ANY LENGTH, in EXEC SQL, which Cobaltite does not take yet'
for n, st in (('select', 'SELECT K INTO :P FROM T'), ('execsp', 'EXECSP P (:P)'), ('call', 'CALL P (:P)')):
    s = P('M', '01 X PIC X(3) VALUE "abc".\n', 'DISPLAY "before"\nCALL "S" USING X', head='$SET SQL\n') + S('S', CA, q(st), link='01 P PIC X ANY LENGTH.\n', using='P')
    nested = s.replace('END PROGRAM M.\n', '') + 'END PROGRAM M.\n'
    for v, t in (('', s), ('-contained', nested)):
        case(f'271-{n}{v}', t, exp=bad(AQ, no='USQ086'), J=bad(), toml='format = 1\n' + ans(st, 'rows = [["a"]]'), ways='rcJKG', K=bad(AQ))
    case(f'271-{n}-ung', s, UQ, exp=bad(AQ, no='USQ086'), J=bad(), toml='format = 1\n' + ans(st, 'rows = [["a"]]'))
def sec(p, h): return P('M', '01 X PIC X(3) VALUE "abc".\n', 'CALL "S" USING X') + S('S', '01 TD PIC X(3) TYPEDEF.\n', f'PERFORM SEC ({p} P)\nGOBACK.\nSEC SECTION ({p} H AS TD).\nDISPLAY "<" H ">".\nEND-S SECTION.\nCONTINUE.', link='01 P PIC X ANY LENGTH.\n', using='P')
case('271-section-ref', sec('REFERENCE', ''), exp=bad('not supported: P, ANY LENGTH, passed to a section, which Cobaltite does not take yet'), J=bad(), ways='rcJK')
case('271-section-val', sec('VALUE', ''), exp=ok('<abc>\n'), J=ANYJ, ways='rcJ', note='the case names no result of its own for BY VALUE')
case('271-passed', P('M', '01 X PIC X(3) VALUE "abc".\n', 'CALL "S" USING X') + S('S', proc='CALL "U" USING P', link='01 P PIC X ANY LENGTH.\n', using='P') + S('U', proc='DISPLAY L', link='01 L PIC X(3).\n', using='L'), exp=bad('P, ANY LENGTH, cannot be passed on by CALL (HRLHLHPDF804): MOVE it to an item of your own and pass that'), J=bad(), ways='rcJK')
# ---- 272 ADDRESS OF PROGRAM and ANY LENGTH
SA = S('S', proc='DISPLAY "S"'); T_ = S('T', proc='DISPLAY "T"')
AP = '01 P1 USAGE PROCEDURE-POINTER.\n01 PP USAGE PROGRAM-POINTER.\n01 DP USAGE POINTER.\n01 NM PIC X(8) VALUE "NOPE".\n'
LP = S('LP', proc='DISPLAY "[" P "]"', link='01 P PIC X ANY LENGTH.\n', using='P')
BODY = 'SET P1 TO ADDRESS OF PROGRAM "S"\nEVALUATE P1\nWHEN ADDRESS OF PROGRAM "S" DISPLAY "T"\nWHEN OTHER DISPLAY "O"\nEND-EVALUATE\nINITIALIZE PP REPLACING PROGRAM-POINTER BY ADDRESS OF PROGRAM "S"\nCALL PP'
case('272ab', P('M', AP, BODY) + SA, exp=ok('T\nS\n'), ways='rcJKG')
case('272ab-any', P('M', AP, BODY + '\nCALL "LP" USING "abc"') + SA + LP, exp=ok('T\nS\n[abc]\n'), J=ANYJ, note='with an ANY LENGTH program beside it')
AD = 'not supported: P, ANY LENGTH, whose address the program uses (ADDRESS OF), which Cobaltite does not take yet'
case('272c', P('M', '', 'CALL "S" USING "abc"') + S('S', '01 QP USAGE POINTER.\n', 'SET QP TO ADDRESS OF P', link='01 P PIC X ANY LENGTH.\n', using='P'), exp=bad(AD), J=bad(), ways='rcJK')
case('272c-if', P('M', '', 'CALL "S" USING "abc"') + S('S', '01 QP USAGE POINTER.\n', 'SET QP TO NULL\nIF ADDRESS OF P = QP DISPLAY "same" END-IF', link='01 P PIC X ANY LENGTH.\n', using='P'), exp=bad(AD), J=bad(), ways='rcJK')
EV = 'SET P1 TO ADDRESS OF PROGRAM "{}"\nEVALUATE P1\nWHEN ADDRESS OF PROGRAM "S" DISPLAY "T"\nWHEN ADDRESS OF PROGRAM NM DISPLAY "N"\nWHEN OTHER DISPLAY "O"\nEND-EVALUATE'
NMJ = bad('not supported in Java: ADDRESS OF PROGRAM with a name in an item, in a condition')
case('272d', P('M', AP, EV.format('S')) + SA + T_, exp=ok('T\n', no='NM'), J=NMJ, ways='rcJK')
case('272d2', P('M', AP, EV.format('T')) + SA + T_, exp=ok('O\n', err='ADDRESS OF PROGRAM NM: no separate program "NOPE" was given, so its value is NULL'), J=NMJ)
case('272e', P('M', AP, 'DISPLAY "before"\nEVALUATE DP\nWHEN ADDRESS OF PROGRAM "S" DISPLAY "T"\nEND-EVALUATE') + SA, exp=bad('the address of a program cannot be compared with that of data'), ways='rcJK')
# ---- 273 external float and ANY LENGTH
HOW = S('HM', '01 K PIC 9(4).\n', 'MOVE FUNCTION LENGTH(P) TO K\nDISPLAY "length " K ": [" P "]"\nMOVE LENGTH OF P TO K\nDISPLAY K', link='01 P PIC X ANY LENGTH.\n', using='P')
case('273a', P('M', '01 G PIC X(7) VALUE "1234567".\n', 'CALL "HM" USING G\nCALL "HM" USING BY CONTENT "abc"') + HOW, exp=ok('length 0007: [1234567]\n0007\nlength 0003: [abc]\n0003\n'), J=ANYJ, ways='rcJK')
case('273b', P('M', '01 G PIC X(7) VALUE "ab     ".\n', 'CALL "S" USING G') + S('S', proc='DISPLAY "[" FUNCTION TRIM(P) "]"', link='01 P PIC X ANY LENGTH.\n', using='P'), exp=ok('[ab]\n'), J=ANYJ)
for f, w in (('LENGTH(A)', '01 K PIC 9(4).\n'), ('SUM(A)', '01 K PIC 9(4).\n')):
    n = f.split('(')[0]; case(f'273c-{n}', P('M', FLOAT + w, f'DISPLAY "before"\nCOMPUTE K = FUNCTION {f}\nDISPLAY K'), exp=bad(sq.format(n)), ways='rcJK')
case('273c-TRIM', P('M', FLOAT, 'DISPLAY "before"\nDISPLAY FUNCTION TRIM(A)'), exp=bad(sq.format('TRIM')), ways='rcJK')
case('273d', P('M', FLOAT, 'CALL "HM" USING BY CONTENT A') + HOW, exp=ok('length 0010: [+1.250E+02]\n0010\n'), J=ANYJ, ways='rcJK')
# ---- 275 the picture in each dialect
RT = P('M', '01 RATE PIC +9.9(3)E+99.\n01 SHOWN PIC 9(5)V9(3).\n', 'MOVE 12.5 TO RATE\nDISPLAY RATE\nMOVE RATE TO SHOWN\nDISPLAY SHOWN')
case('275-MF', RT, exp=ok('+1.250E+01\n00012500\n'), ways='rcJK')
PIC = 'has the picture +9.9(3)E+99'
for d in ('HITACHI', 'HITACHI64', 'IBM'): case(f'275-{d}', RT, f'--dialect {d}', exp=bad(PIC, no='run.floating-point'), ways='rcJK')
for d in ('HITACHI', 'HITACHI64'): case(f'275-comp1-{d}', P('M', '01 F USAGE COMP-1.\n', 'DISPLAY "a"'), f'--dialect {d}', exp=ok('a\n'), ways='rcJ')
FC = 'INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n'
case('275-file', P('M', proc='OPEN OUTPUT F\nMOVE 12.5 TO R\nWRITE R\nCLOSE F', env=FC + "SELECT F ASSIGN TO 'f.dat'.\n", files='FD F.\n01 R PIC +9.9(3)E+99.\n'), '--dialect HITACHI64 --rules h.toml', files={'h.toml': HRULES}, exp=bad(PIC, no='run.files', absent=['f.dat']), ways='rcJK')
# ---- 276, 293 INSPECT TALLYING
XIN = 'not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C)'
c1 = '01 C PIC 9 VALUE 0.\n01 CX REDEFINES C PIC X.\n01 N2 PIC 9 VALUE 0.\n01 TX PIC X(12) VALUE "12131441".\n'
i_a = P('M', FLOAT + c1, 'DISPLAY "before"\nINSPECT A TALLYING C FOR ALL "1" N2 FOR ALL CX\nDISPLAY C N2')
i_b = P('M', FLOAT + c1, 'DISPLAY "before"\nINSPECT TX TALLYING C FOR ALL A\nDISPLAY C')
SHX = 'not supported: INSPECT with COUNT-X and COUNT-1, which share storage, as the manual calls the result undefined'
i_c = P('M', '01 TEXT-IN PIC X(8) VALUE "12131441".\n01 COUNT-1 PIC 9 VALUE 0.\n01 COUNT-X REDEFINES COUNT-1 PIC X.\n01 COUNT-2 PIC 9 VALUE 0.\n', 'INSPECT TEXT-IN TALLYING COUNT-1 FOR ALL "1" COUNT-2 FOR ALL COUNT-X\nDISPLAY COUNT-1 COUNT-2')
i_p = P('M', '01 SS PIC X(8) VALUE "12131441".\n01 PP REDEFINES SS PIC X.\n01 C1 PIC 9 VALUE 0.\n01 C2 PIC 9 VALUE 0.\n', 'INSPECT SS TALLYING C1 FOR ALL "1" C2 FOR ALL "4" BEFORE PP\nDISPLAY C1 C2')
for lv in ('', ' --unspecified URR061=unguaranteed'):
    n = '-ung' if lv else ''
    case('276a-MF' + n, i_a, '--dialect MF' + lv, exp=bad(XIN, no='URR061'), ways='rcJK')
    case('276b-MF' + n, i_b, '--dialect MF' + lv, exp=bad(XIN, no='URR061'), ways='rcJK')
    case('276a-IBM' + n, i_a, '--dialect IBM' + lv, exp=bad(PIC), ways='rcJ')
    for d in ('MF', 'IBM'):
        case(f'276c-{d}{n}', i_c, f'--dialect {d}{lv}', exp=ok('40\n', err='URR061') if lv else bad(SHX), ways='rcJKLG')
    for d in ('HITACHI', 'HITACHI64'):
        case(f'293-{d}{n}', i_c.replace('DISPLAY COUNT-1 COUNT-2', 'MOVE COUNT-1 TO E1 MOVE COUNT-2 TO E2 DISPLAY E1 E2').replace('01 COUNT-2 PIC', '01 E1 PIC Z9.\n01 E2 PIC Z9.\n01 COUNT-2 PIC'), f'--dialect {d}{lv}', exp=ok(' 4 0\n', no='URR061'), ways='rcJKLG', note='edited items, as URR070 refuses DISPLAY of numbers')
        case(f'293-{d}-as-written{n}', i_c, f'--dialect {d}{lv} --unspecified URR070=unguaranteed', exp=ok('40\n', no='URR061'), ways='rcJ')
    case('293-IBM-item' + n, i_p, '--dialect IBM' + lv, exp=ok('40\n', err='URR061') if lv else bad('INSPECT with PP and SS'), ways='rcJK')
    case('293-MF-item' + n, i_p, '--dialect MF' + lv, exp=ok('40\n', no='URR061'), ways='rcJK')
