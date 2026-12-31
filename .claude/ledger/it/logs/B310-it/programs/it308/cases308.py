from ways import case, ok, bad, stop, CASES, HAS
def F(t):
    """Fixed format: a line which begins with 'D ' or '$' has that in column 7, '*' a comment; else the text begins in column 8."""
    o = []
    for l in t.strip('\n').split('\n'):
        o.append('      ' + l if l[:1] in '$*' and l else '      D' + l[1:] if l[:2] == 'D ' or l == 'D' else ('       ' + l).rstrip())
    assert all(len(x.encode('cp932')) <= 72 for x in o), [x for x in o if len(x.encode('cp932')) > 72]
    return '\n'.join(o) + '\n'
def P(name, ws='', body='', *, link='', using='', env='', fs='', end=True, debug=False, inner='', head='', repo='', kind='PROGRAM'):
    """kind='FUNCTION' for a FUNCTION-ID; repo: the functions which the program refers to."""
    conf = ''
    if debug or repo: conf = 'CONFIGURATION SECTION.\n' + ('SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n' if debug else '') + (('REPOSITORY.\n    ' + ' '.join('FUNCTION ' + r for r in repo.split()) + '.\n') if repo else '')
    e = ('ENVIRONMENT DIVISION.\n' + conf + (('INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n' + env) if env else '')) if conf or env else ''
    d = ('FILE SECTION.\n' + fs if fs else '') + ('WORKING-STORAGE SECTION.\n' + ws if ws else '') + ('LINKAGE SECTION.\n' + link if link else '')
    return head + f'IDENTIFICATION DIVISION.\n{kind}-ID. {name}.\n' + e + ('DATA DIVISION.\n' + d if d else '') + f'PROCEDURE DIVISION{using}.\n' + body.rstrip('\n') + '\n' + inner + (f'END {kind} {name}.\n' if end else '')
told = lambda err=(), no=(): ok(None, err=err, no=no)  # the exit code is 0 here too, where no other is given
graph = lambda *calls, **k: dict(told(), calls=list(calls), **k)
def by(ways, err): return dict(bad(err), by=ways.split())  # check --for: which ways are refused, with which words
def fil(*lines, code=0, file='M.cbl'): return dict(told(), code=code, fil003=[(file, l) for l in lines])  # the lines which FIL003 names: check ends with 0, lint with 1
MF, IBM, GC = '--dialect MF', '--dialect IBM', '--dialect GC'
N = lambda i, p='P': f'FUNCTION NUMVAL({p}({i}:1))'
def line(src, text, n=1):  # the number of the n-th line which has this text
    return [i for i, l in enumerate(src.split('\n'), 1) if text in l][n - 1]
clean = told(no='problem: ')
# Java refuses each source with a FUNCTION-ID (MUF-089)
def NOJ(f): return f'not supported yet: the user function {f} in Java'
LINKJ = 'not supported in Java: records of the LINKAGE SECTION which are not parameters and get an address'  # until T1135
def linked(e): return e if 'T1135' in HAS else bad(LINKJ)
def linkedK(k=None): return (k or ok()) if 'T1135' in HAS else by('java', LINKJ)
SEL = '    SELECT F ASSIGN TO "f.dat".\n'
R4 = 'FD F.\n01 R PIC X(4).\n'
UX = {'unix-mf.toml': "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n"}
MU = MF + ' --rules unix-mf.toml'
# The functions of the guide: SHOW shows a line and gives back its argument; ADDUP only computes; CHANGE changes its argument.
SHOW = P('SHOW', '', '    DISPLAY "ACTIVATED " P\n    MOVE P TO R\n    GOBACK.\n', link='01 P PIC 9(4).\n01 R PIC 9(4).\n', using=' USING P RETURNING R', kind='FUNCTION')
ADDUP = P('ADDUP', '', '    COMPUTE R = A + B\n    GOBACK.\n', link='01 A PIC 9(4).\n01 B PIC 9(4).\n01 R PIC 9(5).\n', using=' USING A B RETURNING R', kind='FUNCTION')
CHANGE = P('CHANGE', '', '    MOVE 3 TO P\n    MOVE 7 TO R\n    GOBACK.\n', link='01 P PIC 9(4).\n01 R PIC 9(4).\n', using=' USING P RETURNING R', kind='FUNCTION')
YN = '\n        DISPLAY "YES" ELSE DISPLAY "NO" END-IF\n'
# ==== files: WRITE with and without ADVANCING (T1217, T1298) ====
# ---- 343 T1217 T1298 x T1213 (307): the only WRITE with the phrase is on a debugging line: without the clause the file is a plain one
def c343(d): return F(P('M', '', '    OPEN OUTPUT F\n    MOVE "AA" TO R WRITE R\nD    MOVE "BB" TO R\nD    WRITE R AFTER ADVANCING 1 LINE\n    MOVE "CC" TO R WRITE R\n    CLOSE F\n    DISPLAY "END"\n    GOBACK.\n', env=SEL, fs=R4, debug=d))
S343 = c343(True); L343 = [line(S343, '"AA"'), line(S343, '"CC"')]
case('343-debug', S343, exp=ok('END\n', files={'f.dat': 'AA  \nBB  CC  \n'}), ways='rcJKkLG', K=ok(), k=fil(*L343), L=fil(*L343, code=1), G=graph(statements={'WRITE': 3}))
# way F: sentences and statements over one another; a debugging line stays as it is (docs/using/formatter.md, Source formats: area B, --indent 3)
B343 = '    OPEN OUTPUT F. MOVE "AA" TO R WRITE R.\nD        MOVE   "BB" TO R.\nD    WRITE R AFTER ADVANCING 1 LINE.\n      MOVE    "CC" TO R\n    WRITE R.\n    CLOSE F. IF R NOT = "ZZ" DISPLAY "END" END-IF. GOBACK.\n'
T343 = '    OPEN OUTPUT F.\n    MOVE "AA" TO R\n    WRITE R.\nD        MOVE   "BB" TO R.\nD    WRITE R AFTER ADVANCING 1 LINE.\n    MOVE "CC" TO R\n    WRITE R.\n    CLOSE F.\n    IF R NOT = "ZZ"\n       DISPLAY "END"\n    END-IF.\n    GOBACK.\n'
def f343(b): return F(P('M', '', b, env=SEL, fs=R4, debug=True))
case('343-format', f343(B343), exp=ok('END\n', files={'f.dat': 'AA  \nBB  CC  \n'}), F=dict(ok(files={'f.dat': 'AA  \nBB  CC  \n'}), before=f343(B343), text=f343(T343)), ways='rF')
case('343-plain', c343(False), exp=ok('END\n', files={'f.dat': 'AA  CC  '}), ways='rcJKkLG', K=ok(), k=fil(), L=fil(), G=graph(statements={'WRITE': 2}))
# ---- 344 T1217 x T1254 (307): FROM moves as MOVE into the short record, then the whole area goes to the file; with the phrase the record alone
W344 = '01 A PIC S9(3)V99 COMP-3 VALUE 12.34.\n01 X PIC X(3) VALUE "005".\n'
def c344(ph): return F(P('M', W344, '    OPEN OUTPUT F\n    MOVE ALL "z" TO RL\n    WRITE R FROM A\n    MOVE ALL "y" TO RL\n    WRITE R FROM 7' + ph + '\n    MOVE ALL "x" TO RL\n    WRITE R FROM X\n    CLOSE F\n    DISPLAY "END"\n    GOBACK.\n', env=SEL, fs='FD F.\n01 R PIC 9(4).\n01 RL PIC X(8).\n'))
S344 = c344(' AFTER 1')
case('344-mixed', S344, exp=ok('END\n', files={'f.dat': '0012zzzz\n00070005xxxx\n'}), J=ok('END\n', files={'f.dat': '0012zzzz\n00070005xxxx\n'}), notes='R-', ways='rcJk', k=fil(line(S344, 'WRITE R FROM A'), line(S344, 'WRITE R FROM X')))
case('344-plain', c344(''), exp=ok('END\n', files={'f.dat': '0012zzzz0007yyyy0005xxxx'}), J=ok('END\n', files={'f.dat': '0012zzzz0007yyyy0005xxxx'}), notes='R-', ways='rcJk', k=fil())
# ---- 345 T1217 x T1223 (307): an EXTERNAL file; the program with the phrase is found by the name of its file; two sources, so nothing is told
FE = 'FD F IS EXTERNAL{}.\n01 R PIC X(4).\n'
def c345(mode=''): return {'M.cbl': F(P('M', '', '    OPEN OUTPUT F\n    MOVE "AA" TO R WRITE R\n    CALL "ORDERS"\n    MOVE "CC" TO R WRITE R\n    CLOSE F\n    DISPLAY "END"\n    GOBACK.\n', env=SEL, fs=FE.format(''))), 'ORDERS.cbl': F(P('TAKE-ORDER', '', '    MOVE "BB" TO R\n    WRITE R AFTER 1\n    GOBACK.\n', env=SEL, fs=FE.format(mode)))}
UFI = 'writing without ADVANCING to the EXTERNAL file F, which another program writes with ADVANCING'
case('345-fixed', c345(), exp=ok('END\n', files={'f.dat': 'AA  \nBB  CC  \n'}), assumed='run.program-names', ways='rcJKkG', K=ok(), k=fil(), G=graph('M//#4 > TAKE-ORDER'))
case('345-varying', c345('\n    RECORDING MODE V'), exp=stop(UFI), J=bad('not supported in Java: the EXTERNAL file F, as whether it is written with ADVANCING is not the same in all programs'), assumed='run.program-names', ways='rcJk', k=fil())
# ---- 346 T1217 T1298 x ANY LENGTH (306) x T1254: a contained program writes the GLOBAL record FROM a parameter of any length
S346 = F(P('M', '', '    OPEN OUTPUT F\n    CALL "C" USING BY CONTENT "abc"\n    MOVE "mid" TO R\n    WRITE R AFTER 1\n    CALL "C" USING BY CONTENT "12345678"\n    CLOSE F\n    DISPLAY "END"\n    GOBACK.\n', env=SEL, fs='FD F IS GLOBAL.\n01 R PIC X(6).\n', inner=P('C', '', '    WRITE R FROM X\n    GOBACK.\n', link='01 X PIC X ANY LENGTH.\n', using=' USING X')))
ANYJ = 'not supported in Java: X, whose length is that of the argument (ANY LENGTH); run and compile have it'
case('346', S346, exp=ok('END\n', files={'f.dat': 'abc   \nmid   123456\n'}), J=bad(ANYJ), K=by('java', ANYJ), k=fil(line(S346, 'WRITE R FROM X')), assumed='run.program-names', ways='rcJKk')
# ---- 347 T1217 x CHAIN (306): CHAIN closes the file, with the x"0A" which CLOSE writes; the next program reads it
case('347', F(P('M', '', '    OPEN OUTPUT F\n    MOVE "AA" TO R WRITE R\n    MOVE "BB" TO R WRITE R AFTER 1\n    CHAIN "S".\n', env=SEL, fs=R4) + P('S', '', '    OPEN INPUT F\n    READ F\n    DISPLAY R(1:2) R(6:2)\n    IF R(5:1) = X"0A" AND R(10:1) = X"0A" DISPLAY "LF" END-IF\n    READ F AT END DISPLAY "end" END-READ\n    CLOSE F\n    GOBACK.\n', env=SEL, fs='FD F.\n01 R PIC X(10).\n')), exp=ok('AABB\nLF\nend\n', files={'f.dat': 'AA  \nBB  \n'}), J=bad('not supported in Java: CHAIN is not executed yet'), assumed='run.program-names', ways='rcJ')
# ---- 348 T1217 x T1280: the order of NOBOUND and SSRANGE decides whether a WRITE FROM behind the table is done
def c348(d): return F(P('M', '01 G.\n   03 E PIC X OCCURS 3 VALUE "e".\n   03 BEHIND PIC X(3) VALUE "XYZ".\n01 I PIC 9 VALUE 5.\n', '    OPEN OUTPUT F\n    WRITE R FROM E(1)\n    WRITE R FROM E(2) AFTER 1\n    WRITE R FROM E(I)\n    CLOSE F\n    DISPLAY "END"\n    GOBACK.\n', head='$SET ' + d + '\n', env=SEL, fs=R4))
SUB5 = 'a subscript of E is 5, and has to be from 1 to 3'
case('348-checked', c348('NOBOUND NOBOUNDOPT SSRANGE"1"'), exp=stop(SUB5), ways='rcJ')
case('348-unchecked', c348('SSRANGE"1" NOBOUND NOBOUNDOPT'), exp=ok('END\n', files={'f.dat': 'e   \ne   Y   \n'}), ways='rcJ')
# ==== files which two have open (T0702, T1209) ====
# ---- 349 T0702 T1209 x T1217: a run of two dialects: Micro Focus lists a file which the other one has open: 9/065, and when it is closed a report with both kinds of WRITE
IDX = '    SELECT {0} ASSIGN TO "stock.dat" ORGANIZATION INDEXED\n        ACCESS DYNAMIC RECORD KEY {0}K FILE STATUS {1}.\n'
def fd(f, n=3, extra=''): return f'FD {f}.\n01 {f}R.\n   02 {f}K PIC X.\n   02 {f}V PIC X({n}).\n' + extra
MAKE = '    OPEN OUTPUT F\n    MOVE "1one" TO FR WRITE FR\n    MOVE "2two" TO FR WRITE FR\n    CLOSE F\n'
M349 = P('M', '01 S PIC XX.\n', MAKE + '    OPEN I-O F\n    DISPLAY "M " S\n    CALL "LISTING"\n    MOVE "1new" TO FR REWRITE FR\n    CLOSE F\n    CALL "LISTING"\n    STOP RUN.\n', env=IDX.format('F', 'S'), fs=fd('F'))
L349 = P('LISTING', '01 S PIC XX.\n01 SB REDEFINES S.\n   02 S1 PIC X.\n   02 S2 PIC X COMP-X.\n', '    OPEN INPUT G\n    IF S NOT = "00"\n        DISPLAY "BUSY " S1 S2\n        GOBACK\n    END-IF\n    OPEN OUTPUT L\n    MOVE "HEAD" TO LR\n    WRITE LR AFTER ADVANCING PAGE\n    READ G NEXT\n    PERFORM UNTIL S NOT = "00"\n        WRITE LR FROM GR\n        READ G NEXT\n    END-PERFORM\n    CLOSE L G\n    DISPLAY "LISTED"\n    GOBACK.\n', env=IDX.format('G', 'S') + '    SELECT L ASSIGN TO "list.txt".\n', fs=fd('G') + 'FD L.\n01 LR PIC X(4).\n')
def mixed(d): return f'[project]\nsources = ["."]\n[source]\nformat = "fixed"\ndialect = "{d}"\n[[override]]\nfiles = "sub/**"\ndialect = "mf"\n'
for d, w in (('gc', 'rcJ'), ('iso:1985', 'rcJ'), ('ibm', 'rJ')):  # IBM with MF is not compiled: different rules for CALL
    case('349-' + d.replace(':', ''), {'M.cbl': F(M349), 'sub/LISTING.cbl': F(L349)}, proj=mixed(d), exp=ok('M 00\nBUSY 9065\nLISTED\n', files={'list.txt': '\fHEAD1new2two\n'}), assumed='run.program-names', ways=w)
# ---- 350 T1209 x T1140: the second program of the run has its FILE STATUS in a LINKAGE item which redefines another and is put on an item of the caller
def c350(n=3, status='S2'):
    m = P('M', '01 S PIC XX.\n01 CST PIC XX VALUE "??".\n01 CB REDEFINES CST.\n   02 C1 PIC X.\n   02 C2 PIC X.\n', MAKE + '    OPEN I-O F\n    CALL "POST" USING CST\n    IF C1 = "9" DISPLAY "POST " C1\n    ELSE DISPLAY "POST " CST END-IF\n    MOVE "2new" TO FR REWRITE FR\n    CLOSE F\n    OPEN INPUT F\n    READ F NEXT DISPLAY FR\n    READ F NEXT DISPLAY FR\n    CLOSE F\n    GOBACK.\n', env=IDX.format('F', 'S'), fs=fd('F'))
    p = P('POST', '', '    SET ADDRESS OF S2 TO ADDRESS OF CST\n    OPEN I-O G\n    IF S2 NOT = "00" GOBACK END-IF\n    MOVE "1new" TO GR REWRITE GR\n    CLOSE G\n    GOBACK.\n', link='01 S1 PIC XX.\n01 S2 REDEFINES S1 PIC XX.\n01 CST PIC XX.\n', using=' USING CST', env=IDX.format('G', 'S2'), fs=fd('G', n))
    return F(m + p)
case('350-IBM', c350(), IBM, exp=ok('POST 00\n1new\n2new\n'), ways='rcJK', K=ok())
case('350-GC', c350(), GC, exp=ok('POST 00\n1one\n2new\n'), ways='rcJKB', K=ok())
case('350-MF', c350(), MF, exp=ok('POST 9\n1one\n2new\n'), J=linked(ok('POST 9\n1one\n2new\n')), assumed='run.program-names', ways='rcJK', K=linkedK())
case('350-IBM-length', c350(7), IBM, exp=ok('POST 39\n1one\n2new\n'), ways='rcJ')
case('350-GC-length', c350(7), GC, exp=stop(['not supported: OPEN I-O of the file G (stock.dat) with records of 8 characters, while the run has it open by the file F with records of 4 characters', 'The file was not opened.']), ways='rcJ')
# ---- 351 T1209 x T1270 (307): a relative file of GnuCOBOL whose second key is a counter in COMP-5 which goes below zero
REL = '    SELECT {0} ASSIGN TO "rel.dat" ORGANIZATION RELATIVE\n        ACCESS DYNAMIC RELATIVE KEY {0}K FILE STATUS S.\n'
case('351', F(P('M', '01 S PIC XX.\n01 FK PIC 9(4) COMP-5 VALUE 1.\n01 GK PIC 9(4) COMP-5 VALUE 0.\n', '    OPEN OUTPUT F\n    MOVE "one" TO FR WRITE FR\n    MOVE 2 TO FK\n    MOVE "two" TO FR WRITE FR\n    CLOSE F\n    OPEN I-O F\n    OPEN I-O G\n    DISPLAY S\n    MOVE 1 TO FK\n    MOVE "new" TO FR REWRITE FR\n    SUBTRACT 1 FROM GK\n    READ G INVALID KEY DISPLAY S " " GK END-READ\n    MOVE 1 TO GK\n    READ G\n    DISPLAY S " " GR\n    MOVE 2 TO GK\n    MOVE "NEW" TO GR REWRITE GR\n    CLOSE F\n    CLOSE G\n    OPEN INPUT F\n    READ F NEXT DISPLAY FR\n    READ F NEXT DISPLAY FR\n    CLOSE F\n    STOP RUN.\n', env=REL.format('F') + REL.format('G'), fs='FD F.\n01 FR PIC X(3).\nFD G.\n01 GR PIC X(3).\n')), GC, exp=ok('00\n23 65535\n00 new\nnew\nNEW\n'), ways='rcJKB', K=ok())
# ==== one address for a storage of LINKAGE (T1140, and in Java T1135) ====
CALLS = lambda s: P('M', '01 X PIC X(4) VALUE "abcd".\n01 Y PIC X(4) VALUE "1234".\n', s)
# ---- 352 T1140 x T1203 (307): a contained program with RETURNING: an item which redefines what RETURNING names, and one which redefines the parameter
def c352(ret): return F(P('M', '01 X PIC X(4) VALUE "abcd".\n01 Z PIC X(4) VALUE "----".\n', '    CALL "C" USING X RETURNING Z\n    DISPLAY X " " Z\n    GOBACK.\n', inner=P('C', '01 W PIC X(4) VALUE "WXYZ".\n', '    SET ADDRESS OF B TO ADDRESS OF W\n    MOVE A TO R\n    MOVE "new" TO B\n    DISPLAY W\n    GOBACK.\n', link='01 A PIC X(4).\n01 R PIC X(4).\n01 B REDEFINES ' + ('R' if ret else 'A') + ' PIC X(4).\n', using=' USING A RETURNING R')))
RET = 'not supported yet: setting the address of B, as it redefines R, which is after RETURNING'
def swap(s): return s.replace('       01 R PIC X(4).\n       01 B REDEFINES A PIC X(4).\n', '       01 B REDEFINES A PIC X(4).\n       01 R PIC X(4).\n')
case('352-parameter', swap(c352(False)), exp=ok('new \nabcd WXYZ\n'), assumed='run.byte-order, run.program-names', ways='rcJKG', K=ok(), G=graph('M//#1 > M/C'))
case('352-returning', c352(True), exp=bad(RET), c=bad(RET.replace('not supported yet: ', '')), ways='rcJK', K=by('compile java run', RET))
# ---- 353 T1140 T1135 x T1223 (307): a program found by the name of its file; the link of an item which is no parameter ends with the CALL, or stays by STICKY-LINKAGE
def c353(h=''): return {'M.cbl': F(P('M', '01 N PIC 9 VALUE 1.\n', '    CALL "ORDERS" USING N\n    MOVE 2 TO N\n    CALL "ORDERS" USING N\n    GOBACK.\n')), 'ORDERS.cbl': F(P('TAKE-ORDER', '01 W PIC X(4) VALUE "WXYZ".\n', '    IF N = 1 SET ADDRESS OF B TO ADDRESS OF W END-IF\n    DISPLAY B\n    GOBACK.\n', head=h, link='01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 N PIC 9.\n', using=' USING N'))}
NOADDR = stop('B is used, but it has no address', out='WXYZ\n')
case('353', c353(), exp=NOADDR, J=linked(NOADDR), assumed='run.program-names', ways='rcJK', K=linkedK())
case('353-sticky', c353('$SET STICKY-LINKAGE"2"\n'), exp=ok('WXYZ\nWXYZ\n'), assumed='run.program-names', ways='rcJK', K=ok())
# ---- 354 T1140 T1135 x T1242 (307): two items of one storage: the subscript of one has a part of the other, and the second SET moves both
S354 = P('M', '01 X PIC X.\n', '    CALL "S" USING X\n    GOBACK.\n') + P('S', '01 W PIC X(6) VALUE "111111".\n01 V PIC X(6) VALUE "4x3ab9".\n', '    SET ADDRESS OF B TO ADDRESS OF W\n    SET ADDRESS OF D TO ADDRESS OF V\n    DISPLAY T(' + N(1, 'D') + ')\n    DISPLAY T(' + N(3, 'D') + ')\n    MOVE "Z" TO T(' + N(1, 'D') + ')\n    DISPLAY V " " W\n    GOBACK.\n', link='01 A PIC X(6).\n01 B REDEFINES A.\n   05 T PIC X OCCURS 6.\n01 D REDEFINES A PIC X(6).\n01 LX PIC X.\n', using=' USING LX')
for o, n in ((MF, 'MF'), (IBM, 'IBM'), (GC, 'GC')):
    e = ok('a\n3\n4x3Zb9 111111\n'); case('354-' + n, F(S354), o, assumed='run.program-names' if n == 'MF' else '', exp=e, J=linked(e) if n == 'MF' else e, ways='rcJK' + ('B' if n == 'GC' else ''), K=linkedK() if n == 'MF' else ok())
# ---- 355 T1140 x CICS, T1182 (307): READQ TS gives the address of an item which redefines another; what is changed there is written from a further one
CI = 'format = 1\n[cics]\ntransaction = "TR01"\nterminal = "T001"\nts = []\n'
WQ = "EXEC CICS WRITEQ TS QUEUE('ORDERS-OF-TODAY{}') FROM('{}')\n"
def c355(o): return F(P('M', '01 L PIC S9(4) COMP VALUE 5.\n', '    EXEC CICS WRITEQ TS QNAME("ORDERS-OF-TODAY1")\n        FROM("one  ") LENGTH(L) END-EXEC\n    EXEC CICS READQ TS QNAME("ORDERS-OF-TODAY1")\n        SET(ADDRESS OF B) LENGTH(L) ITEM(1) END-EXEC\n    DISPLAY B\n    MOVE "tw" TO B(1:2)\n    SET ADDRESS OF D TO ADDRESS OF B\n    EXEC CICS WRITEQ TS QNAME("ORDERS-OF-TODAY2")\n        FROM(D) LENGTH(L) END-EXEC\n    EXEC CICS RETURN END-EXEC.\n'.replace('"', "'"), link='01 A PIC X(5).\n01 B REDEFINES A PIC X(5).\n01 D REDEFINES A PIC X(5).\n'))
CICSJ = 'not supported in Java: EXEC CICS'
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('355-' + n, c355(o), o + ' --preprocess', exp=ok(WQ.format(1, 'one  ') + 'one  \n' + WQ.format(2, 'twe  ')), J=bad(CICSJ), toml=CI, ways='rcJK', K=by('java', CICSJ))
# ---- 356 T1140 x T1280: the table is in an item which redefines the parameter, at another address; BOUND by the order of the directives
def c356(d): return F(P('M', '01 X PIC X(6) VALUE "ABCXYZ".\n01 I PIC 9 VALUE 5.\n', '    CALL "S" USING X I\n    GOBACK.\n', head='$SET ' + d + '\n') + P('S', '01 V PIC X(6) VALUE "defUVW".\n', '    DISPLAY E(2)\n    SET ADDRESS OF B TO ADDRESS OF V\n    DISPLAY E(2) A(5:1)\n    DISPLAY E(I)\n    GOBACK.\n', link='01 A PIC X(6).\n01 B REDEFINES A.\n   05 E PIC X OCCURS 3.\n   05 FILLER PIC X(3).\n01 I PIC 9.\n', using=' USING A I'))
case('356-checked', c356('NOBOUND NOBOUNDOPT SSRANGE"1"'), exp=stop(SUB5, out='B\neV\n'), assumed='run.program-names', ways='rcJ')
case('356-unchecked', c356('SSRANGE"1" NOBOUND NOBOUNDOPT'), exp=ok('B\neV\nV\n'), assumed='run.program-names', ways='rcJ')
# ---- 357 T1140, graph: SET of the address of B, a write through B, a read of A; and the graph with --base after the SET is added
def c357(s): return F(P('M', '01 X PIC X(4) VALUE "abcd".\n01 Y PIC X(4) VALUE "1234".\n', '    CALL "S" USING X Y\n    DISPLAY X Y\n    GOBACK.\n') + P('S', '', (f'    SET ADDRESS OF B TO ADDRESS OF C\n' if s else '') + '    MOVE "new" TO B\n    DISPLAY A\n    GOBACK.\n', link='01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 C PIC X(4).\n', using=' USING A C'))
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('357-' + n, c357(True), o, assumed='run.program-names' if n == 'MF' else '', exp=ok('new \nabcdnew \n'), ways='rcJG', G=graph('M//#1 > S', reach={'S//#3': ['S//#2']}))
case('357-base', c357(False), IBM, exp=ok('new \nnew 1234\n'), after={'M.cbl': c357(True)}, ways='rcJI', I=dict(told('SAME AS WHOLE'), calls=['M//#1 > S']))
# ==== functions of the user in conditions (T1144) ====
# ---- 358 T1144 x T1140: an item which redefines another is at the address of the argument beside it
def c358(cond, tail='    DISPLAY X " " B\n', arg='X'): return F(CHANGE + P('M', '01 X PIC 9(4) VALUE 5.\n01 Z PIC 9(4) VALUE 0.\n', '    DISPLAY "M"\n    SET ADDRESS OF B TO ADDRESS OF X\n' + cond + tail + '    STOP RUN.\n', link='01 A PIC X(4).\n01 B REDEFINES A PIC 9(4).\n', repo='CHANGE'))
CJ = bad(NOJ('CHANGE'))
case('358-parts', c358('    IF B = 5 AND CHANGE (X) = 7' + YN + '    MOVE 5 TO X\n    IF CHANGE (X) = 7 AND B = 5' + YN), exp=ok('M\nYES\nNO\n0003 0003\n'), J=CJ, assumed='run.byte-order', ways='rcJK', K=by('java', NOJ('CHANGE')))
case('358-beside', c358('    IF B = CHANGE (X)' + YN), exp=bad('not supported yet: the function CHANGE can change the operand B beside it; MOVE its result to an item in a statement before, and use the item'), J=bad('not supported yet: the function CHANGE'), ways='rcJ')
case('358-before', c358('    MOVE CHANGE (X) TO Z\n    IF B = Z' + YN), exp=ok('M\nNO\n0003 0003\n'), J=CJ, assumed='run.byte-order', ways='rcJ')
LINKA = 'not supported yet: the function CHANGE with B as argument, which is not in WORKING-STORAGE but in LINKAGE; MOVE it to an item of WORKING-STORAGE, and give that'
case('358-argument', c358('    IF X = 5 AND CHANGE (B) = 7' + YN), exp=bad(LINKA), J=bad('not supported yet: the function CHANGE'), K=by('compile java run', LINKA), ways='rcJK')
case('358-copied', c358('    MOVE B TO Z\n    IF X = 5 AND CHANGE (Z) = 7' + YN), exp=ok('M\nYES\n0005 0005\n'), J=CJ, assumed='run.byte-order', ways='rcJ')
# ---- 359 T1144 x T1140: the result of a function moved to an item at an address; a function in a program which is called twice
case('359', F(ADDUP + P('M', '01 X PIC 9(4) VALUE 12.\n01 Y PIC 9(5) VALUE 0.\n', '    CALL "S" USING X Y\n    CALL "S" USING X Y\n    DISPLAY X " " Y\n    STOP RUN.\n') + P('S', '01 U PIC 9(4).\n01 V PIC 9(5) VALUE 0.\n', '    MOVE A TO U\n    IF B = 0 SET ADDRESS OF BR TO ADDRESS OF V END-IF\n    MOVE ADDUP (U U) TO BR\n    DISPLAY B " " V\n    MOVE 1 TO B\n    DISPLAY V\n    GOBACK.\n', link='01 A PIC 9(4).\n01 B PIC 9(5).\n01 BR REDEFINES B PIC 9(5).\n', using=' USING A B', repo='ADDUP')), exp=ok('00024 00024\n00001\n00024 00024\n00001\n0012 00000\n'), J=bad(NOJ('ADDUP')), assumed='run.byte-order, run.program-names', ways='rcJ')
# ---- 360 T1144 x T1280: the subscript of an argument is asked only where the function is reached; without BOUND it is refused before the run
T360 = '01 G.\n   05 T PIC 9(4) OCCURS 3 VALUE 1.\n   05 BEHIND PIC 9(4) VALUE 5.\n01 I PIC 9 VALUE 4.\n01 A PIC 9 VALUE 0.\n'
def c360(d): return F(SHOW.replace('IDENT', '$SET ' + d + '\nIDENT', 1) + P('M', T360, '    IF A = 1 AND SHOW (T (I)) = 5' + YN + '    IF A = 0 AND SHOW (T (I)) = 5' + YN + '    STOP RUN.\n', repo='SHOW'))
SJ = bad(NOJ('SHOW'))
NOB = 'not supported yet: the function SHOW beside T (I), whose subscript is not checked with NOBOUNDOPT; give BOUND'
case('360-checked', c360('NOBOUND NOBOUNDOPT SSRANGE"1"'), exp=stop('a subscript of T is 4, and has to be from 1 to 3', out='NO\n'), J=SJ, assumed='run.byte-order', ways='rcJ')
case('360-unchecked', c360('SSRANGE"1" NOBOUND NOBOUNDOPT'), exp=bad(NOB), J=bad('not supported yet: the function SHOW'), ways='rcJ')
# ---- 361 T1144 x T1213 (307): a condition with a function over two debugging lines
def c361(d): return F(SHOW + P('M', '01 X PIC 9(4) VALUE 5.\n', '    DISPLAY "M"\nD    IF SHOW (X) = 1\nD      OR 5 DISPLAY "YES" END-IF\n    STOP RUN.\n', repo='SHOW', debug=d))
case('361-debug', c361(True), exp=ok('M\nACTIVATED 0005\nACTIVATED 0005\nYES\n'), J=SJ, assumed='run.byte-order', ways='rcJKLG', K=by('java', NOJ('SHOW')), L=told(no='SHOW'), G=graph(statements={'IF SHOW': 1}, unknown={'IF SHOW': ['user-function']}))
def f361(b): return F(SHOW + P('M', '01 X PIC 9(4) VALUE 5.\n', b + 'D    IF   SHOW (X) = 1\nD      OR 5 DISPLAY "YES" END-IF.\n    STOP RUN.\n', repo='SHOW', debug=True))
case('361-format', f361('      DISPLAY\n    "M".\n'), exp=ok('M\nACTIVATED 0005\nACTIVATED 0005\nYES\n'), F=dict(ok(), before=f361('      DISPLAY\n    "M".\n'), text=f361('    DISPLAY "M".\n')), assumed='run.byte-order', ways='rF')
case('361-plain', c361(False), exp=ok('M\n'), J=SJ, assumed='run.byte-order', ways='rcJG', G=graph(statements={'IF SHOW': 0}))
# ---- 362 T1144 x T1242 (307): beside the function a subscript with a part of an item, in IF, EVALUATE and SEARCH
case('362', F(SHOW + ADDUP + P('M', '01 P PIC X(3) VALUE "231".\n01 G.\n   05 T PIC 9(4) OCCURS 3 INDEXED BY IX.\n01 X PIC 9(4) VALUE 5.\n01 Y PIC 9(4) VALUE 4.\n', f'    MOVE 1 TO T(1) MOVE 5 TO T(2) MOVE 9 TO T(3)\n    IF T({N(1)}) = SHOW (X){YN}    EVALUATE ADDUP (X Y)\n        WHEN T({N(1)}) DISPLAY "TWO"\n        WHEN T({N(2)}) DISPLAY "THREE"\n    END-EVALUATE\n    SET IX TO 1\n    SEARCH T AT END DISPLAY "none"\n        WHEN T(IX) = ADDUP (X Y)\n            SET Y TO IX DISPLAY "AT " Y\n    END-SEARCH\n    STOP RUN.\n', repo='SHOW ADDUP')), exp=ok('ACTIVATED 0005\nYES\nTHREE\nAT 0003\n'), J=bad([NOJ('SHOW'), NOJ('ADDUP')]), assumed='run.byte-order', ways='rcJ')
# ---- 363 T1144 x T1195 (307): $SET REMAINDER between the function and the program which refers to it: each DIVIDE by its place
RM = P('RM', '01 Q PIC 9.\n', '    DIVIDE -7 BY P GIVING Q REMAINDER R\n    GOBACK.\n', link='01 P PIC 9.\n01 R PIC S99.\n', using=' USING P RETURNING R', kind='FUNCTION')
case('363', F(RM + P('M', '01 K PIC 9 VALUE 2.\n01 Q PIC 9.\n01 R PIC S99 SIGN LEADING SEPARATE.\n', '$SET REMAINDER"2"\n    IF RM (K) = -1 OR -13' + YN + '    IF RM (K) = -1' + YN + '    DIVIDE -7 BY 2 GIVING Q REMAINDER R\n    DISPLAY R\n    STOP RUN.\n', repo='RM')), exp=ok('YES\nNO\n-01\n'), J=bad(NOJ('RM')), assumed='run.byte-order', ways='rcJ')
# ---- 364 T1144 x T1223 (307): the function calls a program by the name of its file: as often as the function is activated
ASK = P('ASK', '', '    CALL "ORDERS" USING P\n    MOVE P TO R\n    GOBACK.\n', link='01 P PIC 9(4).\n01 R PIC 9(4).\n', using=' USING P RETURNING R', kind='FUNCTION')
case('364', {'M.cbl': F(ASK + P('M', '01 X PIC 9(4) VALUE 5.\n01 A PIC 9 VALUE 0.\n', '    IF A = 1 AND ASK (X) = 5' + YN + '    IF ASK (X) = 1 OR 5' + YN + '    EVALUATE ASK (X)\n        WHEN 5 DISPLAY "FIVE"\n        WHEN OTHER DISPLAY "OTHER"\n    END-EVALUATE\n    STOP RUN.\n', repo='ASK')), 'ORDERS.cbl': F(P('TAKE-ORDER', '01 N PIC 9 VALUE 0.\n', '    ADD 1 TO N\n    DISPLAY "O" N " " L\n    GOBACK.\n', link='01 L PIC 9(4).\n', using=' USING L'))}, exp=ok('NO\nO1 0005\nO2 0005\nYES\nO3 0005\nFIVE\n'), J=bad(NOJ('ASK')), assumed='run.byte-order, run.program-names', ways='rcJG', G=graph('ASK//#1 > TAKE-ORDER', unknown={'IF ASK': ['user-function'], 'EVALUATE ASK': ['user-function']}))
# ---- 365 T1144 x T1217 T1298: a report whose loop ends by a function, and whose lines a function gives; a function which has the file itself is refused
FL = '    SELECT F ASSIGN TO "f.dat".\n'
S365 = F(ADDUP + P('M', '01 I PIC 9(4) VALUE 1.\n01 N PIC 9(4) VALUE 5.\n', '    OPEN OUTPUT F\n    MOVE "HEAD" TO R\n    WRITE R AFTER PAGE\n    PERFORM UNTIL ADDUP (I N) = 8 OR 9\n        MOVE ADDUP (I I) TO RN\n        WRITE R\n        ADD 1 TO I\n    END-PERFORM\n    MOVE "END" TO R\n    WRITE R AFTER 1\n    CLOSE F\n    DISPLAY I\n    STOP RUN.\n', repo='ADDUP', env=FL, fs='FD F.\n01 R PIC X(5).\n01 RN PIC 9(5).\n'))
case('365', S365, exp=ok('0003\n', files={'f.dat': '\fHEAD 0000200004\nEND  \n'}), J=bad(NOJ('ADDUP')), k=fil(line(S365, 'WRITE R', 2)), L=fil(line(S365, 'WRITE R', 2), code=1), assumed='run.byte-order', ways='rcJkL')
LOG = P('LOGGED', '', '    OPEN EXTEND F\n    MOVE P TO R WRITE R\n    CLOSE F\n    MOVE P TO Q\n    GOBACK.\n', link='01 P PIC 9(4).\n01 Q PIC 9(4).\n', using=' USING P RETURNING Q', env=SEL, fs=R4, kind='FUNCTION')
case('365-inside', F(LOG + P('M', '01 X PIC 9(4) VALUE 5.\n', '    IF LOGGED (X) = 1 OR 5' + YN + '    STOP RUN.\n', repo='LOGGED')), exp=bad(['not supported yet: the function LOGGED has a file; read and write it in the program'] + [f'not supported yet: the function LOGGED has {v}; do it in the program' for v in ('OPEN', 'WRITE', 'CLOSE')], absent=['f.dat']), ways='rcJ')
# ---- 366 T1144 x T0702: the function calls a program which opens the relative file which the first program has open: Micro Focus keeps its own table
TRY = P('TRY-IT', '01 K PIC 9(4).\n', '    OPEN INPUT G\n    IF S = "00" CLOSE G END-IF\n    GOBACK.\n', link='01 S PIC XX.\n', using=' USING S', env='    SELECT G ASSIGN TO "rel.dat" ORGANIZATION RELATIVE\n        RELATIVE KEY K FILE STATUS S.\n', fs='FD G.\n01 GR PIC X(3).\n')
ST = P('STATE-OF', '01 S PIC XX.\n', '    CALL "TRY-IT" USING S\n    MOVE S TO R\n    GOBACK.\n', link='01 P PIC 9(4).\n01 R PIC XX.\n', using=' USING P RETURNING R', kind='FUNCTION')
case('366', F(ST + P('M', '01 S PIC XX.\n01 K PIC 9(4) VALUE 1.\n01 X PIC 9(4) VALUE 1.\n01 Z PIC XX.\n01 ZB REDEFINES Z.\n   02 Z1 PIC X.\n   02 Z2 PIC X COMP-X.\n', '    OPEN OUTPUT F\n    MOVE "one" TO FR WRITE FR\n    CLOSE F\n    OPEN INPUT F\n    IF STATE-OF (X) = "35" OR "00" DISPLAY "READ" END-IF\n    CLOSE F\n    OPEN I-O F\n    IF STATE-OF (X) = "00" DISPLAY "WRONG" END-IF\n    MOVE STATE-OF (X) TO Z\n    DISPLAY Z1 " " Z2\n    CLOSE F\n    STOP RUN.\n', repo='STATE-OF', env='    SELECT F ASSIGN TO "rel.dat" ORGANIZATION RELATIVE\n        RELATIVE KEY K FILE STATUS S.\n', fs='FD F.\n01 FR PIC X(3).\n') + TRY), exp=ok('READ\n9 065\n'), J=bad(NOJ('STATE-OF')), assumed='run.byte-order, run.program-names', ways='rcJ')
# ---- 367 T1144 x T1203 (307): a contained program with RETURNING asks the function; the REPOSITORY of the program around it holds for it
case('367', F(ADDUP + P('M', '01 X PIC 9(4) VALUE 12.\n01 Y PIC 9(4) VALUE 30.\n01 OK-1 PIC 9.\n', '    CALL "C" USING X Y RETURNING OK-1\n    DISPLAY OK-1\n    MOVE 31 TO Y\n    CALL "C" USING X Y RETURNING OK-1\n    DISPLAY OK-1\n    STOP RUN.\n', repo='ADDUP', inner=P('C', '01 U PIC 9(4).\n01 V PIC 9(4).\n', '    MOVE A TO U MOVE B TO V\n    EVALUATE TRUE\n        WHEN ADDUP (U V) = 42 MOVE 1 TO R\n        WHEN OTHER MOVE 0 TO R\n    END-EVALUATE\n    GOBACK.\n', link='01 A PIC 9(4).\n01 B PIC 9(4).\n01 R PIC 9.\n', using=' USING A B RETURNING R'))), exp=ok('1\n0\n'), J=bad(NOJ('ADDUP')), assumed='run.byte-order, run.program-names', ways='rcJG', G=graph('M//#1 > M/C', 'M//#4 > M/C', unknown={'EVALUATE TRUE': ['user-function']}))
# ==== a site as downstream: COBOL Server 2.3J, Shift_JIS, a rule file, a batch of several sources ====
# ---- 368 T1217 T1298 x T1140 T1135 x T1223: a list with a heading; the program found by its file looks a price up at an address
SITE = '--dialect MF:VC-2.3-U2 --encoding Shift_JIS --directives NOTRUNC'
M368 = P('M', '01 I PIC 9.\n01 TT.\n   05 TN PIC X(6) OCCURS 3.\n01 PRICE PIC 9(4).\n01 TOTAL PIC 9(4) VALUE 0.\n', '    MOVE "りんご" TO TN(1) MOVE "梨" TO TN(2)\n    MOVE "桃" TO TN(3)\n    OPEN OUTPUT L\n    MOVE "売上" TO LR\n    WRITE LR AFTER ADVANCING PAGE\n    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3\n        CALL "PRICES" USING I PRICE\n        ADD PRICE TO TOTAL\n        MOVE TN(I) TO LN\n        MOVE PRICE TO LP\n        WRITE LR\n    END-PERFORM\n    MOVE "計" TO LN MOVE TOTAL TO LP\n    WRITE LR AFTER 1\n    CLOSE L\n    DISPLAY TOTAL\n    STOP RUN.\n', env='    SELECT L ASSIGN TO "list.txt".\n', fs='FD L.\n01 LR.\n   05 LN PIC X(6).\n   05 LP PIC 9(4).\n')
PR = P('PRICE-OF', '01 W1 PIC X(8) VALUE "01200080".\n01 W2 PIC X(8) VALUE "0300".\n', '    EVALUATE TRUE\n        WHEN I < 3 SET ADDRESS OF PB TO ADDRESS OF W1\n            MOVE PE(I) TO OUT-P\n        WHEN OTHER SET ADDRESS OF PB TO ADDRESS OF W2\n            MOVE PE(I - 2) TO OUT-P\n    END-EVALUATE\n    GOBACK.\n', link='01 PA PIC X(8).\n01 PB REDEFINES PA.\n   05 PE PIC 9(4) OCCURS 2.\n01 I PIC 9.\n01 OUT-P PIC 9(4).\n', using=' USING I OUT-P')
J368 = ok('0500\n', files={'list.txt': '\f売上      りんご0120梨    0080桃    0300\n計    0500\n'.encode('cp932').decode('latin1')})
S368 = {'M.cbl': F(M368).encode('cp932'), 'PRICES.cbl': F(PR).encode('cp932')}
# with a platform the rule is not assumed any more (T1150 of 309, design/mf-case-default.md)
case('368', S368, SITE + ' --rules unix-mf.toml', files=UX, exp=J368, J=linked(J368), notes='I+ TOTAL+', ways='rcJKk', K=linkedK(), k=fil(line(F(M368), 'WRITE LR', 2)))
# ---- 369 T0702 T1209, IBM, a night's update: the master is changed by the main program and by two others, one of which only reads it; one leaves it open
DEL = '    SELECT {0} ASSIGN TO MASTER ORGANIZATION INDEXED\n        ACCESS DYNAMIC RECORD KEY {0}K FILE STATUS S.\n'
def sub369(n, b): return P(n, '01 S PIC XX.\n', b, env=DEL.format('G'), fs=fd('G'))
M369 = P('M', '01 S PIC XX.\n', MAKE.replace('    CLOSE F\n', '    MOVE "3old" TO FR WRITE FR\n    CLOSE F\n') + '    OPEN I-O F\n    CALL "ADDS"\n    MOVE "4" TO FK READ F\n    DISPLAY S " " FR\n    MOVE "4sum" TO FR REWRITE FR\n    CALL "SHOWS"\n    CALL "DROPS"\n    MOVE "3" TO FK READ F INVALID KEY DISPLAY S END-READ\n    CLOSE F\n    CALL "SHOWS"\n    STOP RUN.\n', env=DEL.format('F'), fs=fd('F'))
SH = '    OPEN INPUT G\n    READ G NEXT\n    PERFORM UNTIL S NOT = "00"\n        DISPLAY GR " " WITH NO ADVANCING\n        READ G NEXT\n    END-PERFORM\n    DISPLAY S\n    CLOSE G\n    GOBACK.\n'
S369 = F(M369 + sub369('ADDS', '    OPEN I-O G\n    MOVE "4new" TO GR WRITE GR\n    CLOSE G\n    GOBACK.\n') + sub369('DROPS', '    OPEN I-O G\n    MOVE "3" TO GK DELETE G\n    GOBACK.\n') + sub369('SHOWS', SH))
case('369', S369, IBM, env={'DD_MASTER': 'master.dat'}, exp=ok('00 4new\n1one 2two 3old 4sum 10\n23\n1one 2two 4sum 10\n'), ways='rcJK', K=ok())
# ==== only with T1125: one list of the checks of an operation ====
if 'T1125' in HAS:
    ALLOC = '    CALL "CBL_ALLOC_MEM" USING PT BY VALUE 6 0\n        RETURNING RC\n'
    PTR = '01 PT POINTER.\n01 RC PIC 9(9) COMP-5.\n01 K PIC 9 VALUE 1.\n'
    # ---- 380 T1125 T1135 x T1140: a called program puts what redefines a record of LINKAGE on new memory; the next CALL finds no address
    def c380(b): return F(P('M', '01 N PIC 9 VALUE 1.\n', '    CALL "S" USING N\n    MOVE 2 TO N\n    CALL "S" USING N\n    GOBACK.\n') + P('S', PTR, '    IF N = 1\n' + ALLOC + '        SET ADDRESS OF B TO PT\n        MOVE 5 TO TN(1)\n    END-IF\n    DISPLAY "at " TN(1)\n' + b + '    GOBACK.\n', link='01 A PIC X(6).\n01 B REDEFINES A.\n   05 TN PIC 9(4) COMP-5 OCCURS 3.\n01 N PIC 9.\n', using=' USING N'))
    case('380-turn', c380('    ADD 1 TO K TN(K)\n    DISPLAY K " " TN(2)\n'), exp=stop('TN is used, but what is in it is not known', out='at 00005\n'), J=linked(stop('TN is used, but what is in it is not known', out='at 00005\n')), assumed='run.byte-order, run.display-comp-5, run.program-names', notes='K+ TN+', ways='rcJ')
    A380 = stop('B is used, but it has no address', out='at 00005\n2 00001\n')
    case('380-again', c380('    MOVE 0 TO TN(2)\n    ADD 1 TO K TN(K)\n    DISPLAY K " " TN(2)\n'), exp=A380, J=linked(A380), assumed='run.byte-order, run.display-comp-5, run.program-names', notes='K+ TN+', ways='rcJ')
    # ---- 381 T1125 x T1140: SET ADDRESS OF B moves D, which has the subscript of the next receiver
    def c381(s): return F(P('M', PTR + '01 OLD.\n   05 OT PIC 9(4) COMP-5 OCCURS 3 VALUE 0.\n01 PG.\n   05 E POINTER OCCURS 3.\n', ALLOC + '    SET ADDRESS OF D TO ADDRESS OF OLD\n' + s + '    DISPLAY "after"\n    IF E(1) = PT DISPLAY "E(1)" END-IF\n    GOBACK.\n', link='01 A PIC X(6).\n01 B REDEFINES A PIC X(6).\n01 D REDEFINES A.\n   05 TN PIC 9(4) COMP-5 OCCURS 3.\n'))
    case('381-one', c381('    SET ADDRESS OF B E(TN(1) + 1) TO PT\n'), exp=stop('TN is used, but what is in it is not known'), assumed='run.byte-order, run.program-names', ways='rcJ')
    case('381-three', c381('    SET ADDRESS OF B TO PT\n    MOVE 0 TO TN(1)\n    SET E(TN(1) + 1) TO PT\n'), exp=ok('after\nE(1)\n'), assumed='run.byte-order, run.program-names', ways='rcJ')
    # ---- 382 T1125 x T1144: an argument which ACCEPT left without a value is no use where the function is not reached
    SHOWX = SHOW.replace('SHOW', 'SHOWX').replace('PIC 9(4)', 'PIC X(4)')
    def c382(a): return F(SHOWX + P('M', f'01 A PIC 9 VALUE {a}.\n01 X PIC X(4).\n01 VN PIC X(8) VALUE "NOPE_308".\n', '    ACCEPT X FROM ENVIRONMENT VN\n    DISPLAY "M"\n    IF A = 1 AND SHOWX (X) = "abcd"' + YN + '    STOP RUN.\n', repo='SHOWX'))
    case('382-left-out', c382(0), exp=ok('M\nNO\n'), J=bad(NOJ('SHOWX')), assumed='run.byte-order', ways='rcJ')
    case('382-reached', c382(1), exp=stop('is used, but ACCEPT ... FROM ENVIRONMENT left it undefined', out='M\n'), J=bad(NOJ('SHOWX')), assumed='run.byte-order', ways='rcJ')
    # ---- 383 T1125 x T1209: IBM: one SELECT writes a short record, the other reads it into a longer area
    V383 = '    SELECT {0} ASSIGN TO "v.dat" ORGANIZATION INDEXED\n        ACCESS DYNAMIC RECORD KEY {0}K FILE STATUS S.\n'
    def fv(f): return f'FD {f} RECORD VARYING FROM 3 TO 7 DEPENDING ON UL.\n01 {f}S.\n   05 {f}K PIC X.\n   05 {f}1 PIC 9(4) COMP.\n01 {f}L.\n   05 FILLER PIC X.\n   05 {f}N PIC 9(4) COMP OCCURS 3.\n'
    def c383(n): return F(P('M', '01 S PIC XX.\n01 UL PIC 9(4) COMP VALUE 3.\n01 K PIC 9 VALUE 0.\n', f'    OPEN OUTPUT F\n    MOVE "1" TO FK MOVE 5 TO F1 WRITE FS\n    CLOSE F\n    OPEN I-O F\n    OPEN I-O G\n    MOVE {n * 2 + 1} TO UL\n    MOVE "2" TO FK MOVE 6 TO FN(1) FN(2) FN(3)\n    IF UL = 3 WRITE FS ELSE WRITE FL END-IF\n    MOVE "2" TO GK\n    READ G\n    DISPLAY S " " UL\n    ADD 1 TO K GN(K)\n    ADD 1 TO K GN(K)\n    DISPLAY K " " GN(1) " " GN(2)\n    CLOSE F\n    CLOSE G\n    GOBACK.\n', env=V383.format('F') + V383.format('G'), fs=fv('F') + fv('G')))
    case('383-short', c383(1), IBM, exp=stop('GN is used, but READ left it undefined', out='00 0003\n'), notes='UL+ K+ GN+ K+ GN+', ways='rcJ')
    case('383-long', c383(3), IBM, exp=ok('00 0007\n2 0007 0007\n'), notes='UL+ K+ GN+ K+ GN+', ways='rcJ')
    # ---- 384 T1125 x T1195 (307) x T1280: the remainder is stored at the element which the quotient gives, by the rule of the place, while bytes are not known
    B384 = '    DIVIDE -7 BY 2 GIVING K REMAINDER TN(K)\n    DISPLAY K " " TN(3)\n'
    def c384(d): return F(P('M', PTR + '01 C PIC 9(3) VALUE 0.\n01 Z PIC 9 VALUE 0.\n01 EE VALUE "123".\n   05 E PIC 9 OCCURS 3.\n', ALLOC + '    SET ADDRESS OF T TO PT\n' + B384 + '$SET REMAINDER"2"\n' + B384 + '    COMPUTE C = 1 / Z + E(Z)\n        ON SIZE ERROR DISPLAY "size"\n    END-COMPUTE\n    GOBACK.\n', head='$SET ' + d + '\n', link='01 T.\n   05 TN PIC S9(4) COMP-5 OCCURS 3.\n'))
    for d, n in (('NOBOUND NOBOUNDOPT SSRANGE"1"', 'checked'), ('SSRANGE"1" NOBOUND NOBOUNDOPT', 'unchecked')): case('384-' + n, c384(d), notes='K- K- C-', assumed='run.byte-order, run.program-names', exp=ok('3 -00013\n3 -00001\nsize\n'), ways='rcJ')
# ==== only with T1135: a LINKAGE record at an address in Java ====
if 'T1135' in HAS:
    # ---- 385 T1135 x T1140 x T1203 (307): RETURNING ADDRESS OF what redefines another record; the pointer comes from a contained program
    case('385', F(P('M', '01 W PIC X(4) VALUE "wxyz".\n', '    CALL "S" USING W\n    DISPLAY W\n    GOBACK.\n') + P('S', '', '    CALL "C" USING LX RETURNING ADDRESS OF B\n    DISPLAY B\n    SET ADDRESS OF D TO ADDRESS OF B\n    MOVE "new" TO D\n    DISPLAY B\n    GOBACK.\n', link='01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 D REDEFINES A PIC X(4).\n01 LX PIC X(4).\n', using=' USING LX', inner=P('C', '', '    SET P TO ADDRESS OF Q\n    GOBACK.\n', link='01 Q PIC X(4).\n01 P POINTER.\n', using=' USING Q RETURNING P'))), exp=ok('wxyz\nnew \nnew \n'), assumed='run.byte-order, run.program-names', ways='rcJK', K=ok())
    # ---- 386 T1135 x T1217 x T1254: records of a report FROM an item at an address, and the number of lines in one which redefines it
    case('386', F(P('M', '01 X PIC X(4) VALUE "2bcd".\n', '    CALL "S" USING X\n    GOBACK.\n') + P('S', '01 V PIC X(4) VALUE "1xyz".\n', '    OPEN OUTPUT F\n    SET ADDRESS OF B TO ADDRESS OF V\n    SET ADDRESS OF D TO ADDRESS OF V\n    WRITE R FROM B\n    WRITE R FROM B AFTER ADVANCING LN LINES\n    SET ADDRESS OF D TO ADDRESS OF C\n    WRITE R FROM B AFTER ADVANCING LN LINES\n    WRITE R FROM B\n    CLOSE F\n    GOBACK.\n', link='01 A PIC X(4).\n01 B REDEFINES A PIC X(4).\n01 D REDEFINES A.\n   05 LN PIC 9.\n   05 FILLER PIC X(3).\n01 C PIC X(4).\n', using=' USING C', env=SEL, fs='FD F.\n01 R PIC X(6).\n')), exp=ok('', files={'f.dat': '1xyz  \n1xyz  \n\n2bcd  2bcd  \n'}), assumed='run.program-names', ways='rcJ')
