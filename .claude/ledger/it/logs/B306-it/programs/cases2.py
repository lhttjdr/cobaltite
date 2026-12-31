import re
from ways import case, ok, bad
from cases_b306 import *
MFN = guide('files.md', 'mkdir -p a b')  # not used; the program is above it
_t = open(f'{ROOT}/docs/using/files.md').read(); _i = _t.index('program-id. mfnames'); _s = _t.rindex('```cobol\n', 0, _i) + 9
GF = _t[_s:_t.index('```', _s)]
UM = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n"
FS = {'f1.txt': 'ONE\n', 'b/f.txt': 'TWO\n', 'a/keep': '', 'dol.txt': 'DOL\n', 'lit.txt': 'LIT\n', 'unix-mf.toml': UM}
EN = {'dd_FILE1': 'f1.txt', 'dd_DIR': 'a;b;', 'Z': 'lit.txt', '$Z': 'dol.txt'}
OC = '--dialect MF:OC-4.1 --rules unix-mf.toml'
GOUT = 'dd: 00\nONE\nlist: 00\nTWO\nmade\nnone: 35\next: 00\nDOL\n'
# ---- 277, 289 names of files
case('277b', {'mfnames.cbl': GF}, OC, exp=ok(GOUT, files={'a/g.txt': 'NEW\n'}), env=EN, files=FS, fmt=False, ways='rcJ')
def hf(assign, ws='', org='', extra=''): return P('M', "01 S PIC XX.\n" + ws, extra + 'OPEN OUTPUT F\nDISPLAY S\nMOVE "NEW" TO REC\nWRITE REC\nCLOSE F', env=FC + f'SELECT F ASSIGN TO {assign}{org} FILE STATUS S.\n', files='FD F.\n01 REC PIC X(3).\n')
HF = {'h.toml': HRULES}; LS = ' ORGANIZATION LINE SEQUENTIAL'
for tag, a, ws, ex, name in (('dollar', '"$FILE1"', '', '', '$FILE1'), ('space', '"f.dat rest"', '', '', 'f.dat'), ('item', 'NN', '01 NN PIC X(10).\n', 'MOVE "f.dat rest" TO NN\n', 'f.dat'), ('nul', 'NN', "01 NN PIC X(6) VALUE X'662E64617400'.\n", '', 'f.dat'), ('STDOUT', '"STDOUT"', '', '', 'STDOUT'), ('stdout', '"./stdout"', '', '', 'stdout')):
    for o, org, body in (('seq', '', 'NEW'), ('line', LS, 'NEW\n')):
        case(f'277a-{tag}-{o}', hf(a, ws, org, ex), '--dialect HITACHI64 --rules h.toml', exp=ok('00\n', files={name: body}, absent=['f1.txt', 'dol.txt']) if o == 'seq' else bad('there is no rule for run.files.line-sequential (text files, 3021-3-602-50, pp. 145 and 146, which are not done yet)', absent=['f1.txt', 'dol.txt', name]), env={'dd_FILE1': 'f1.txt', '$FILE1': 'dol.txt', 'Z': 'lit.txt', '$Z': 'dol.txt'}, files=HF)
case('277a-ext', hf('EXTERNAL UT-Z', '', ''), '--dialect HITACHI64 --rules h.toml', exp=None, env={'Z': 'lit.txt', '$Z': 'dol.txt'}, files=HF, note='no expected text in the case but that no variable is read')
case('277a-norules', hf('"$FILE1"'), '--dialect HITACHI64', exp=bad('there are no rules for run.files.assigned-name, run.files.length-of-record, run.files.rest-of-area, run.files.status and run.files.record-contains'))
def mfo(a, extra=''): return P('M', '01 S PIC XX.\n', f'DISPLAY "before"\nOPEN OUTPUT F\nDISPLAY S\nCLOSE F', env=FC + f'SELECT F ASSIGN TO "{a}"{LS} FILE STATUS S.\n', files='FD F.\n01 REC PIC X(3).\n')
for tag, a, e, t in (('F-only', '$F', {'F': 'x.txt'}, 'not supported: the file $F, with $, as F is set'), ('alone', '$', {}, 'not supported: the file $, with $ before what is no one file name'), ('list', '$F', {'dd_F': 'a;b'}, 'not supported: the file $F, whose environment variable dd_F is a;b: forcing the mapping with $'), ('cobdata', 'F', {'dd_F': 'a;b', 'COBDATA': 'cd'}, 'whose environment variable has several paths, a;b, of which a has no separator, while COBDATA is set')):
    case(f'289-{tag}', mfo(a), OC, exp=bad(t, out='before\n', absent=['x.txt', 'F', '$F']), env=e, files=FS)
case('289-empty', mfo('DIR/f.txt').replace('OPEN OUTPUT', 'OPEN INPUT'), OC, exp=bad('not supported: the file DIR/f.txt, which is in none of the paths a/f.txt;b/f.txt, but is f.txt', out='before\n'), env={'dd_DIR': 'a;b;'}, files={'unix-mf.toml': UM, 'f.txt': 'x\n', 'a/keep': '', 'b/keep': ''})
# ---- 278 ANY LENGTH in dialects
ONLYS = lambda h: S('S', proc='DISPLAY "[" P "]"', link='01 P PIC X ANY LENGTH.\n', using='P').replace('DIVISION USING P', f'DIVISION {h} P')
CALLER = P('M', '01 X PIC X(3) VALUE "abc".\n', 'CALL "S" USING X')
for h in ('USING', 'CHAINING'):
    case(f'278a-MF-{h}', CALLER + ONLYS(h), exp=ok('[abc]\n'), J=ANYJ, ways='rcJKG')
    for d in ('HITACHI', 'HITACHI64'):
        case(f'278a-{d}-{h}', CALLER + ONLYS(h), f'--dialect {d}', exp=bad(ANYD if h == 'USING' else '', no='run.arithmetic'), ways='rcJKG')
    case(f'278a-HITACHI-{h}-alone', ONLYS(h), '--dialect HITACHI', exp=bad(ANYD if h == 'USING' else ''), ways='rcJ', note='the called program alone')
case('278b-MF', P('M', '01 X PIC X(3) VALUE "ABC".\n', 'CALL "S" USING X') + S('S', '01 C PIC X(3) VALUE "ABD".\n', 'IF P NOT >= C DISPLAY "operator" ELSE DISPLAY "no" END-IF', link='01 P PIC X ANY LENGTH.\n', using='P'), exp=ok('operator\n'), J=ANYJ, ways='rcJK')
HB = '01 A PIC X(3) VALUE "555".\n01 B PIC X(3) VALUE "444".\n01 C PIC X(3) VALUE "777".\n01 D PIC X(3) VALUE "333".\n'
HP = "IF A NOT >= C AND D DISPLAY 'wrong' ELSE DISPLAY 'not >= is the operator' END-IF\nIF A > B AND NOT <> C OR D DISPLAY 'not <> is logical' END-IF"
case('278b-HITACHI', P('M', HB, HP), '--dialect HITACHI', exp=ok('not >= is the operator\nnot <> is logical\n'), ways='rcJK')
for v, r in (('VC-4.0', None), ('VC-5.0', ok('[abc]\n')), ('VC-4.0-contained', ok('[abc]\n'))):
    s = CALLER + ONLYS('USING')
    if 'contained' in v: s = s.replace('END PROGRAM M.\n', '') + 'END PROGRAM M.\n'
    case(f'278c-{v}', s, '--rules MF --dialect MF:' + v.replace('-contained', ''), exp=r or bad('P cannot have ANY LENGTH: S is not in another program, where Micro Focus has it from Visual COBOL and Enterprise Developer 5.0 on (HRLHLHPDF403); describe P with its length, as PIC X(n)'), J=ANYJ if r else bad(), ways='rcJK')
# ---- 279 Hitachi and names which begin like quoted words
HN = '01 C0 PIC 9 VALUE 5.\n01 C_X PIC X VALUE "x".\n01 PROGRAM1 PIC X(4) VALUE "PROG".\n01 FUNCTION1 PIC X(4) VALUE "FUNC".\n01 PROCEDURE1 PIC X(4) VALUE "PROC".\n'
HL = 'IF C0 > 4 AND NOT <> 9 OR 0 DISPLAY "not <> is logical" END-IF\nDISPLAY C_X PROGRAM1 FUNCTION1 PROCEDURE1'
for d in ('HITACHI', 'HITACHI64'):
    case(f'279-{d}', P('M', HN, 'IF C0 NOT >= 7 AND 3 DISPLAY "wrong" ELSE DISPLAY "not >= is the operator" END-IF\n' + HL), f'--dialect {d}', exp=ok('not >= is the operator\nnot <> is logical\nxPROGFUNCPROC\n'), ways='rcJKkLGF', k=ok(), note='condition as in the guide')
ENT = P('M', '01 X PIC X VALUE "1".\n01 Y PIC X VALUE "2".\n', 'CALL "S" USING X CALL "E" USING Y CALL "F" USING X CALL "G" USING Y', stop='GOBACK.') + '''IDENTIFICATION DIVISION.
PROGRAM-ID. S.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
SPECIAL-NAMES. CALL-CONVENTION 0 IS C0 CALL-CONVENTION 0 IS PASCAL1 CALL-CONVENTION 0 IS C_X.
DATA DIVISION.
LINKAGE SECTION.
01 A PIC X.
PROCEDURE DIVISION USING A.
DISPLAY A GOBACK. ENTRY "E" C0 USING A. DISPLAY "E" A GOBACK. ENTRY "F" PASCAL1 USING A. DISPLAY "F" A GOBACK.
ENTRY "G" C_X USING A. DISPLAY "G" A GOBACK.
END PROGRAM S.
'''
EJ = bad('not supported in Java yet: ENTRY E with USING')
case('279-entry', ENT, exp=ok('1\nE2\nF1\nG2\n'), J=EJ, ways='rcJKkLG', k=ok())
# ---- 281 CHAIN in Hitachi, signed DISPLAY
for d in ('HITACHI', 'HITACHI64'): case(f'281-{d}', P('M', proc='DISPLAY "before"\nCHAIN "S"') + SS, f'--dialect {d}', exp=bad('not supported: CHAIN "S"'), ways='rcJK')
case('281-signed', P('M', "01 A PIC S9(3) VALUE -12.\n01 B PIC S9(3) VALUE 12.\n01 T PIC S9(3) SIGN TRAILING SEPARATE VALUE -12.\n", "DISPLAY A ' ' B ' ' T"), '--dialect HITACHI --unspecified URR070=unguaranteed', exp=ok('-012 +012 012-\n'), J=bad('by the rule run.display-numbers = "sign-in-front"'))
# ---- 283, 284 COPY before the program
CP = {'pre.cpy': '      * nothing but a comment\n'}
CH = P('M', '01 X PIC X(5) VALUE "ABCDE".\n', 'DISPLAY "M " NO ADVANCING\nCHAIN "S" USING X\nDISPLAY "not run"', stop='CONTINUE.') + S('S', link='01 P PIC X(3).\n', using='P', proc='DISPLAY P NO ADVANCING\nEXIT PROGRAM.\nDISPLAY " after"')
LEAD = 'COPY "pre.cpy".\n'; PRE = '--dialect MF --preprocess -I .'
CPF = {'pre.cpy': '*> nothing but a comment\n'}
case('283-present', LEAD + CH, PRE, exp=ok('M ABC after\n'), J=CHJ, files=CPF, ways='rcJKkLGF', k=ok(), L=ok(), F=ok())
case('283-missing', LEAD + CH, PRE, exp=bad('pre.cpy', no='incomplete'), J=bad('pre.cpy', no='incomplete'), ways='rcJKkLG')
case('283-nopid', LEAD + CH.replace('IDENTIFICATION DIVISION.\nPROGRAM-ID. M', 'PROGRAM-ID. M', 1), PRE, exp=ok('M ABC after\n'), J=CHJ, files=CPF, ways='rcJKk', k=ok())
case('283-contained', LEAD + P('M', '', 'CHAIN "C"', end=False) + S('C', proc='DISPLAY "C"') + 'END PROGRAM M.\n', PRE, exp=bad('CHAIN of C: the program which CHAIN passes control to must not be a program in another (HRLHLHPDF806)'), files=CPF, ways='rcJK')
N4 = '01 C0 PIC 9 VALUE 5.\n01 PROGRAM1 PIC X(4) VALUE "PROG".\n01 PROCEDURE1 PIC X(4) VALUE "PROC".\n01 FUNCTION1 PIC X(4) VALUE "FUNC".\n01 PROGRAM_X PIC X(4) VALUE "UNDE".\n01 P USAGE POINTER.\n'
AD4 = ''.join(f'SET P TO ADDRESS OF {n}\nSET ADDRESS OF L TO P\nDISPLAY L\n' for n in ('PROGRAM1', 'PROCEDURE1', 'FUNCTION1', 'PROGRAM_X')) + 'IF ADDRESS OF PROGRAM_X = P DISPLAY "same" END-IF\nIF ADDRESS OF PROGRAM1 = P DISPLAY "wrong" END-IF'
AO = ok('PROG\nPROC\nFUNC\nUNDE\nsame\n')
case('284-names', LEAD + P('M', N4, AD4, link='01 L PIC X(4).\n'), PRE, exp=AO, files=CPF, ways='rcJKkLGF', k=ok(), F=ok())
case('284-names-missing', LEAD + P('M', N4, AD4, link='01 L PIC X(4).\n'), PRE, exp=bad('pre.cpy', no='incomplete'), ways='rcJKkL')
case('284-names-copy-inside', LEAD + P('M', 'COPY "it.cpy".\n', AD4, link='01 L PIC X(4).\n'), PRE, exp=AO, files={**CPF, 'it.cpy': N4}, ways='rcJ')
case('284-entry', LEAD + ENT, PRE, exp=ok('1\nE2\nF1\nG2\n'), J=EJ, files=CPF, ways='rcJKkLGF', k=ok(), F=ok())
case('284-entry-none', (LEAD + ENT).replace(' USING Y', '').replace(' USING X', '').replace(' USING A', '').replace('DISPLAY A ', 'DISPLAY "S" ').replace('" A GOBACK', '" GOBACK').replace('LINKAGE SECTION.\n01 A PIC X.\n', ''), PRE, exp=ok('S\nE\nF\nG\n'), files=CPF, ways='rcJ', note='CALLS-1761 form')
# ---- 285, 290 INITIALIZE with CONSTANT
def g(a): return '01 T TYPEDEF PIC X CONSTANT VALUE "Q".\n01 G.\n' + a + ' 05 V1 USAGE T.\n 05 V2 PIC X VALUE "z".\n'
IA = 'not yet: INITIALIZE of G, which has A: no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out)'
for n, st, o in (('', 'INITIALIZE G', 'Q \n'), ('-repl', 'INITIALIZE G REPLACING ALPHANUMERIC BY "W"', 'QW\n')):
    case('285-float' + n, P('M', g(' 05 A PIC +9.9(3)E+99.\n'), f'DISPLAY "before"\n{st}\nDISPLAY V1 V2'), exp=bad(IA), ways='rcJK', K=bad(IA))
    case('285-none' + n, P('M', g(''), f'{st}\nDISPLAY V1 V2'), exp=ok(o), ways='rcJK')
case('285-g2', P('M', G2, 'DISPLAY "before"\nINITIALIZE G2'), exp=bad(D914), ways='rcJK', K=bad(D914))
case('290', P('M', g('') + AP, 'INITIALIZE G\nDISPLAY V1 V2\nSET P1 TO ADDRESS OF PROGRAM "S"\nEVALUATE P1\nWHEN ADDRESS OF PROGRAM "S" DISPLAY "T"\nWHEN OTHER DISPLAY "O"\nEND-EVALUATE\nIF P1 NOT = ADDRESS OF PROGRAM "S" DISPLAY "ne" ELSE DISPLAY "eq" END-IF\nINITIALIZE PP REPLACING PROGRAM-POINTER BY ADDRESS OF PROGRAM "S"\nCALL PP') + SA, exp=ok('Q \nT\neq\nS\n'), ways='rcJKG')
# ---- 294, 295, 296 OpenTP1
CB = 'MOVE A TO N\nDISPLAY N\n'
FL = '01 FL PIC +9.9(3)E+99 VALUE "+1.250E+02".\n01 N PIC 9(5)V9(3).\n'
RC = 'MOVE "CALL" TO C\nCALL "CBLDCRPC" USING A RIN ROUT\nDISPLAY R " " OUT-DATA\n'
FP = S('U', '01 N PIC 9(5)V9(3).\n', 'MOVE FP TO N\nDISPLAY N\nMOVE 2.5 TO FP', link='01 FP PIC +9.9(3)E+99.\n', using='FP')
case('294', P('M', RPC + INOUT + FL, OPEN + RC + 'MOVE FL TO N\nDISPLAY N\nCALL "U" USING FL\nMOVE FL TO N\nDISPLAY N\n' + CLOSE) + FP, exp=ok('00000\n00000 HELLO     \n00125000\n00125000\n00002500\n00000\n'), J=TPJ, toml=SV, ways='rcJK')
GA = RPC.replace(' 02 SVC', ' 02 SVC') + INOUT.replace(' 02 IN-DATA PIC X(20) VALUE "WORLD".', ' 02 IN-DATA.\n  03 FL PIC +9.9(3)E+99 VALUE "+1.250E+02".\n  03 FILLER PIC X(10) VALUE SPACES.').replace('VALUE 5', 'VALUE 10') + '01 N PIC 9(5)V9(3).\n'
case('294-group', P('M', GA, OPEN + RC + 'MOVE FL TO N\nDISPLAY N\n' + CLOSE), exp=ok('00000\n00000 HELLO     \n00125000\n00000\n'), J=TPJ, toml=SV, ways='rcJ')
case('294-item', P('M', RPC + FL, 'CALL "CBLDCRPC" USING FL\nDISPLAY "after"'), exp=bad(['UTP005', 'PCBL0027', 'needs 13']), J=TPJ, toml=S1, ways='rcJ', note='CALL CBLDCRPC USING A with A itself the float, as the case writes: 10 bytes are no area of CBLDCRPC; no expected text')
SVC = S('SV', '01 K PIC 9(4).\n', 'DISPLAY "IN"', link='01 LI PIC X(20).\n01 LL PIC S9(9) COMP.\n01 P PIC X ANY LENGTH.\n01 LR PIC S9(9) COMP.\n', using='LI LL P LR')
PG = S1 + '[[opentp1.services]]\ngroup = "SVGRP"\nname = "GREET"\nprogram = "SV"\n'
NS = 'not supported: [opentp1] in the description of a compiled program: it has requests, a service program of RPC or XATMI, MCF, or DAM/TAM files, which compiled programs do not execute yet; nothing was executed'
case('295', {'M.cbl': P('M', RPC + INOUT, OPEN + RC), 'SV.cbl': SVC}, exp=bad('calls SV, whose parameter P has ANY LENGTH, which is only for a CALL from COBOL (HRLHLHPDF403)', out='00000\n'), c=bad(NS), J=bad(), toml=PG, ways='rcJKLG')
case('295-cobol', {'M.cbl': P('M', '01 I PIC X(20) VALUE "i".\n01 LL PIC S9(9) COMP VALUE 1.\n', 'CALL "SV" USING I LL "abc" LL'), 'SV.cbl': SVC}, exp=ok('IN\n'), J=ANYJ, ways='rcJ', note='the same program by a CALL from COBOL')
case('295-HITACHI', {'M.cbl': P('M', RPC + INOUT, OPEN + RC), 'SV.cbl': SVC}, '--dialect HITACHI', exp=bad(ANYD), J=bad(), toml=PG, ways='rcJK')
PT = '01 PE USAGE PROCEDURE-POINTER.\n'
TOLD = 'PE is called, but it has the address that SET ... TO ENTRY gave for "CBLDCRPC", a routine of the run-time system'
case('296-pointer', P('M', RPC + PT, 'SET PE TO ENTRY "CBLDCRPC"\nDISPLAY "set"\nCALL PE USING A\nDISPLAY R'), exp=bad(TOLD, out='set\n'), J=TPJ, toml=S1, ways='rcJK')
case('296-name', P('M', RPC + PT + AP, OPEN + BODY) + SA, exp=ok('00000\nT\nS\n'), J=TPJ, toml=S1, ways='rcJK')
case('296-address', P('M', RPC + AP, 'SET P1 TO ADDRESS OF PROGRAM "CBLDCRPC"\nIF P1 = NULL DISPLAY "null" ELSE DISPLAY "address" END-IF\n' + OPEN), exp=None, toml=S1, ways='rcJ', note='the case gives no expected text')
# ---- 297, 298 names of files with CHAIN and ANY LENGTH
RD = lambda disp: f'OPEN INPUT F\nREAD F\nDISPLAY "{disp} " S " " REC\nCLOSE F\n'
FE_ = FC + f'SELECT F ASSIGN TO "$FILE1"{LS} FILE STATUS S.\n'; FF = 'FD F.\n01 REC PIC X(3).\n'
FT_ = {'f1.txt': 'hi\n', 'unix-mf.toml': UM, 'a/keep': '', 'b/keep': ''}
case('297', P('M', '01 S PIC XX.\n', RD('M') + 'CHAIN "T"', env=FE_, files=FF) + S('T', '01 S PIC XX.\n', RD('T'), env=FE_, files=FF), OC, exp=ok('M 00 hi \nT 00 hi \n'), J=CHJ, env={'dd_FILE1': 'f1.txt'}, files=FT_, ways='rcJK')
case('297-open', P('M', '01 S PIC XX.\n', 'OPEN INPUT F\nREAD F\nDISPLAY "M " S " " REC\nCHAIN "T"', env=FE_, files=FF) + S('T', '01 S PIC XX.\n', 'OPEN EXTEND F\nDISPLAY S\nCLOSE F\n' + RD('T'), env=FE_, files=FF), OC, exp=ok('M 00 hi \n00\nT 00 hi \n'), J=CHJ, env={'dd_FILE1': 'f1.txt'}, files=FT_, note='M leaves the file open')
L1 = FC + f'SELECT F ASSIGN TO "DIR/g.txt"{LS} FILE STATUS S.\n'
case('297-list', P('M', '01 S PIC XX.\n', 'OPEN OUTPUT F\nMOVE "NEW" TO REC\nWRITE REC\nDISPLAY S\nCHAIN "T"', env=L1, files=FF) + S('T', '01 S PIC XX.\n', RD('T'), env=L1, files=FF), OC, exp=ok('00\nT 00 NEW\n', files={'a/g.txt': 'NEW\n'}), J=CHJ, env={'dd_DIR': 'a;b;'}, files=FT_)
case('297-none', P('M', '01 S PIC XX.\n', 'CHAIN "T"', env=FE_, files=FF) + S('T', '01 S PIC XX.\n', 'OPEN INPUT F\nDISPLAY S', env=FE_, files=FF), OC, exp=ok('35\n', absent=['$FILE1', 'FILE1']), J=CHJ, files=FT_)
WS_ = '01 S PIC XX.\n'
WR = S('W', WS_, 'OPEN EXTEND F\nWRITE REC FROM P\nDISPLAY S\nCLOSE F', link='01 P PIC X ANY LENGTH.\n', using='P', env=FE_, files='FD F.\n01 REC PIC X(12).\n')
RR = S('Q', WS_, 'OPEN INPUT F\nREAD F INTO P\nDISPLAY S "[" P "]"\nCLOSE F', link='01 P PIC X ANY LENGTH.\n', using='P', env=FE_, files='FD F.\n01 REC PIC X(12).\n')
CL = P('M', '01 X3 PIC X(3) VALUE "abc".\n01 X10 PIC X(10) VALUE "0123456789".\n01 GG.\n 05 G3 PIC X(3) VALUE "---".\n 05 G7 PIC X(7) VALUE "behind.".\n', 'CALL "W" USING X3\nCALL "W" USING X10\nCALL "Q" USING G3\nDISPLAY GG')
case('298', CL + WR + RR, OC.replace('MF:OC-4.1', 'MF'), exp=ok('00\n00\n00[abc]\nabcbehind.\n', files={'f1.txt': 'abc\n0123456789\n'}), J=ANYJ, env={'dd_FILE1': 'f1.txt'}, files={'f1.txt': '', 'unix-mf.toml': UM}, ways='rcJK', note='ANY LENGTH is from Visual COBOL 2.1 on, so MF without OC-4.1')
case('298-list', (CL + WR + RR).replace('"$FILE1"', '"DIR/h.txt"'), OC.replace('MF:OC-4.1', 'MF'), exp=ok('00\n00\n00[abc]\nabcbehind.\n', files={'a/h.txt': 'abc\n0123456789\n'}), J=ANYJ, env={'dd_DIR': 'a;b;'}, files={'unix-mf.toml': UM, 'a/keep': '', 'b/keep': ''}, note='OPEN EXTEND makes the file in the first directory')
case('298-none', S('M', WS_, 'OPEN INPUT F\nDISPLAY S', env=FE_.replace('$FILE1', '$NONE'), files=FF), OC, exp=ok('35\n'), files=FT_)
