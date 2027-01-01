from ways import case, ok, bad, stop, guide, CASES, HAS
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
def fil(*lines, code=0, file='M.cbl'): return dict(told(), code=code, fil003=[(file, l) for l in lines])  # the lines which FIL003 names: check ends with 0, lint with 1
MF, IBM, GC = '--dialect MF', '--dialect IBM', '--dialect GC'
def line(src, text, n=1):  # the number of the n-th line which has this text
    return [i for i, l in enumerate(src.split('\n'), 1) if text in l][n - 1]
clean = told(no='problem: ')
# Java refuses each source with a FUNCTION-ID (MUF-089)
def NOJ(f): return f'not supported yet: the user function {f} in Java'
SEL = '    SELECT F ASSIGN TO "f.dat".\n'
R4 = 'FD F.\n01 R PIC X(4).\n'
UX = {'unix-mf.toml': "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n"}
MU = MF + ' --rules unix-mf.toml'
SHOW = P('SHOW', '', '    DISPLAY "ACTIVATED " P\n    MOVE P TO R\n    GOBACK.\n', link='01 P PIC 9(4).\n01 R PIC 9(4).\n', using=' USING P RETURNING R', kind='FUNCTION')
YN = '\n        DISPLAY "YES" ELSE DISPLAY "NO" END-IF\n'
IDX = '    SELECT {0} ASSIGN TO "{1}" ORGANIZATION INDEXED\n        ACCESS {2} RECORD KEY {0}K FILE STATUS S.\n'
def fd(f, n=3): return f'FD {f}.\n01 {f}R.\n   02 {f}K PIC X.\n   02 {f}V PIC X({n}).\n'
def shares(a, b): return f'not supported: SET with {a} and {b}, which share storage, as the manual calls the result undefined'
FORMAT = 30 if 'T1306' in HAS else 29  # of the graph
PN, BO = 'run.program-names', 'run.byte-order'
HELD = ''  # Java's notes on SET JX IX TO TI(JX), for 392, 396, 397 and 434 alike: 'JX+ IX+' on a tree without t1156-java (9b7eb56224)
LONG = '01 PRODUCT PIC X(4) VALUE "AB12".\n01 LONGER REDEFINES PRODUCT PIC X(6).\n'
ALLOC = '    CALL "CBL_ALLOC_MEM" USING PT BY VALUE 40 0\n        RETURNING RC\n'
PTR = '01 PT POINTER.\n01 RC PIC 9(9) COMP-5.\n'
def swapped(src, old, new):  # an example of the guide with the change which the guide tells
    assert src.startswith('NOT ON') or src.count(old) == 1, (old, src); return src.replace(old, new)
# ==== the certain ones: T1178, T1156, T1276, T1318 ====
# ---- 387 T1276 x T1318 x T1217 (308): the bytes behind the first description go into a file, whose name has a space at its end
def c387(second=''): return F(P('M', LONG, '    OPEN OUTPUT F\n    WRITE R FROM LONGER\n' + second + '    CLOSE F\n    DISPLAY "END"\n    GOBACK.\n', env='    SELECT F ASSIGN TO "o.dat ".\n', fs='FD F.\n01 R PIC X(6).\n'))
for o, n, tail in ((MF, 'MF', '  '), (IBM, 'IBM', '\0\0'), (GC, 'GC', '\0\0')):
    case('387-' + n, c387(), o, exp=ok('END\n', files={'o.dat': 'AB12' + tail}, absent=['o.dat ']), ways='rcJ' + ('B' if n == 'GC' else ''))
case('387-lines', c387('    WRITE R FROM LONGER AFTER 1\n'), exp=ok('END\n', files={'o.dat': 'AB12  \nAB12  \n'}, absent=['o.dat ']), ways='rcJ')
case('387-byte', c387(), MF + ' --directives DEFAULTBYTE"0"', exp=ok('END\n', files={'o.dat': 'AB12\0\0'}, absent=['o.dat ']), ways='rcJ')
# ---- 388 T1318 x T0702 T1209 (308): "rel.dat " and "rel.dat" are one file: two SELECTs have it open at once
REL = '    SELECT {0} ASSIGN TO "{1}" ORGANIZATION RELATIVE\n        ACCESS DYNAMIC RELATIVE KEY {0}K FILE STATUS S.\n'
S388 = F(P('M', '01 S PIC XX.\n01 FK PIC 9(4) VALUE 1.\n01 GK PIC 9(4) VALUE 1.\n', '    OPEN OUTPUT F\n    MOVE "one" TO FR WRITE FR\n    MOVE 2 TO FK\n    MOVE "two" TO FR WRITE FR\n    CLOSE F\n    OPEN I-O F\n    OPEN I-O G\n    IF S(1:1) = "9" DISPLAY "BUSY" CLOSE F GOBACK END-IF\n    DISPLAY S\n    MOVE 1 TO FK\n    MOVE "new" TO FR REWRITE FR\n    READ G\n    DISPLAY S " " GR\n    MOVE 2 TO GK\n    MOVE "NEW" TO GR REWRITE GR\n    CLOSE F\n    CLOSE G\n    OPEN INPUT F\n    READ F NEXT DISPLAY FR\n    READ F NEXT DISPLAY FR\n    CLOSE F\n    GOBACK.\n', env=REL.format('F', 'rel.dat ') + REL.format('G', 'rel.dat'), fs='FD F.\n01 FR PIC X(3).\nFD G.\n01 GR PIC X(3).\n'))
case('388-MF', swapped(swapped(S388, '       01 S PIC XX.\n', '       01 S PIC XX.\n       01 SB REDEFINES S.\n          05 S1 PIC X.\n          05 S2 PIC X COMP-X.\n'), 'DISPLAY "BUSY"', 'DISPLAY "BUSY " S1 S2'), exp=ok('BUSY 9065\n', absent=['rel.dat ']), ways='rcJ')
for o, n in ((IBM, 'IBM'), (GC, 'GC')): case('388-' + n, S388, o, exp=ok('00\n00 new\nnew\nNEW\n', absent=['rel.dat ']), ways='rcJ' + ('B' if n == 'GC' else ''))
# ---- 389 T1156 x T1276: pointers and object references in what lies behind the first description
S389 = F(P('M', '01 X PIC X(4) VALUE "ABCD".\n01 A.\n   05 P1 USAGE POINTER.\n01 R REDEFINES A.\n   05 Q1 USAGE POINTER.\n   05 Q2 USAGE POINTER.\n', '    SET P1 TO ADDRESS OF X\n    SET Q2 TO P1\n    SET ADDRESS OF L TO Q2\n    DISPLAY L\n    SET Q1 TO P1\n    DISPLAY "after"\n    GOBACK.\n', link='01 L PIC X(4).\n'))
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('389-' + n, S389, o, exp=stop(shares('P1', 'Q1'), out='ABCD\n'), assumed=BO if n == 'MF' else '', ways='rcJk', k=told('SET with P1 and Q1', no=['SET with P1 and Q2', 'problem: ']))
case('389-accepted', S389, MF + ' --unspecified URR061=unguaranteed', exp=ok('ABCD\nafter\n', err='URR061'), assumed=BO, ways='rcJ')
case('389-objects', F(P('M', '01 A EXTERNAL PIC X(4).\n01 R REDEFINES A.\n   05 R1 PIC X(4).\n   05 O1 OBJECT REFERENCE.\n   05 O2 OBJECT REFERENCE.\n01 O3 OBJECT REFERENCE.\n', '    SET O3 TO O1\n    SET O2 TO O1\n    IF O2 = NULL AND O3 = NULL DISPLAY "null"\n        ELSE DISPLAY "other" END-IF\n    GOBACK.\n')), exp=ok('null\n'), assumed=BO, ways='rcJ')
# ---- 390 T1178 x T1276 T1318 T1156: a mistake in the copied entry: nothing runs and no file is made; with the word put right the program of 387 runs
def c390(cpy): return dict(src={'M.cbl': F(P('M', '01 PRODUCT PIC X(4) VALUE "AB12".\n01 LONGER REDEFINES PRODUCT\n    COPY TAIL.\n01 P1 USAGE POINTER.\n01 P2 REDEFINES P1 USAGE POINTER.\n', '    OPEN OUTPUT F\n    WRITE R FROM LONGER\n    CLOSE F\n    DISPLAY "END"\n    IF PRODUCT = "none" SET P2 TO P1 END-IF\n    GOBACK.\n', env='    SELECT F ASSIGN TO "o.dat ".\n', fs='FD F.\n01 R PIC X(6).\n'))}, files={'TAIL.cpy': F(cpy)})
# beside the mistake run tells what follows from it, as before T1178
NU = ['TAIL.cpy:1:22: not understood: "A"', 'M.cbl:13:8: the length of LONGER is not known: part of this entry was not understood', 'not supported: LONGER, as it does not have storage of its own, nor is it a parameter']
MIST = dict(told(['TAIL.cpy:1:22: problem: not understood: "A"', 'the length of LONGER is not known', 'SET with P1 and P2']), code=1)
for o, n in ((MF, 'MF'), (IBM, 'IBM')):
    case('390-mistake-' + n, opts=o + ' --preprocess', exp=bad(NU, absent=['o.dat', 'o.dat ']), k=MIST, L=dict(told('TAIL.cpy:1:22: problem: not understood: "A"'), code=1), K=dict(bad('not understood: "A"'), by=['compile', 'java', 'run']), ways='rcJkLK', **c390('PIC X(6) VALU "A".'))
    case('390-right-' + n, opts=o + ' --preprocess', exp=ok('END\n', files={'o.dat': 'AB12' + ('  ' if n == 'MF' else '\0\0')}), assumed=BO if n == 'MF' else '', k=told('SET with P1 and P2', no=['problem: ', 'not understood']), ways='rcJk', **c390('PIC X(6).'))
# ---- 391 T1178, graph: the copybook is put right, and the graph with --base is the whole one
S391 = {'M.cbl': F(P('M', '01 N\n    COPY PART.\n01 X PIC X(6) VALUE "abc".\n', '    CALL "S" USING X\n    MOVE X TO N\n    DISPLAY N\n    GOBACK.\n')), 'S.cbl': F(P('S', '', '    MOVE "new" TO L\n    GOBACK.\n', link='01 L PIC X(6).\n', using=' USING L'))}
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('391-' + n, S391, o + ' --preprocess', files={'PART.cpy': F('PIC X(6) VALU "A".')}, after={'../PART.cpy': F('PIC X(6).')}, ways='I', I=dict(told('SAME AS WHOLE'), calls=['M//#1 > S']))
# ---- 392 T1156 x T1125 (308): the sender is taken once, so the element which has no value is not looked at; when it is the sender, the run stops
case('392', F(P('M', PTR + '01 N PIC 9.\n01 T.\n   05 E PIC X OCCURS 9 INDEXED BY IX.\n', ALLOC + '    SET ADDRESS OF TT TO PT\n    SET JX TO 2\n    SET TI(1) TO JX\n    SET JX TO 1\n    SET JX IX TO TI(JX)\n    SET N TO IX\n    DISPLAY N\n    SET JX IX TO TI(JX)\n    DISPLAY "after"\n    GOBACK.\n', link='01 TT.\n   05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.\n')), exp=stop('TI is used, but what is in it is not known', out='2\n'), assumed=BO + ', ' + PN, notes=f'{HELD} N- N+ {HELD}', ways='rcJ')
# ---- 437 T1156 x T1125 (308): IBM: the subscript of a later pointer is that of before the statement, and so is the look whether it has a value: `known` is the one TN which has one
def c437(known, n=2): return F(P('M', '01 UL PIC 9(4) COMP VALUE 2.\n01 Q1 USAGE POINTER.\n01 N REDEFINES Q1 PIC S9(9) COMP.\n01 TPS.\n   05 TP USAGE POINTER OCCURS 3.\n01 W PIC X.\n', f'    OPEN OUTPUT UF\n    MOVE "AB" TO US WRITE US\n    CLOSE UF\n    OPEN INPUT UF\n    READ UF\n    SET TP(1) TP(2) TP(3) TO ADDRESS OF W\n    MOVE 1 TO TN({known})\n    MOVE {n} TO N\n    DISPLAY "in"\n    SET Q1 TP(TN(N + 1)) TO NULL\n    IF TP(1) = NULL DISPLAY "1 null" END-IF\n    GOBACK.\n', env='    SELECT UF ASSIGN TO "f.dat".\n', fs='FD UF RECORD VARYING FROM 2 TO 8 DEPENDING ON UL.\n01 US PIC X(2).\n01 UR.\n   05 UA PIC X(2).\n   05 TN PIC 9(4) COMP OCCURS 3.\n'))
case('437-before', c437(3), IBM, exp=ok('in\n1 null\n'), notes='UL+', ways='rcJ')
case('437-turn', c437(1), IBM, exp=stop('TN is used, but READ left it undefined', out='in\n'), notes='UL+', ways='rcJ')
# ---- 393 T1156 x T1140 (308): SET ADDRESS OF NODE moves D, which redefines it, and D has the subscript of the next receiver
def c393(s): return F(P('M', '01 R1.\n   05 K1 PIC 9 VALUE 1.\n01 R2.\n   05 K2 PIC 9 VALUE 2.\n01 Q USAGE POINTER.\n01 G.\n   05 QE USAGE POINTER OCCURS 2.\n', '    SET QE(1) QE(2) TO NULL\n    SET ADDRESS OF NODE TO ADDRESS OF R1\n    SET Q TO ADDRESS OF R2\n' + s + '    IF QE(1) = Q DISPLAY "first" END-IF\n    IF QE(2) = Q DISPLAY "second" END-IF\n    DISPLAY KD\n    GOBACK.\n', link='01 NODE PIC X.\n01 D REDEFINES NODE.\n   05 KD PIC 9.\n'))
case('393-MF', c393('    SET ADDRESS OF NODE QE(KD) TO Q\n'), exp=ok('second\n2\n'), assumed=BO, ways='rcJ')
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('393-remedy-' + n, c393('    SET QE(KD) TO Q\n    SET ADDRESS OF NODE TO Q\n'), o, exp=ok('first\n2\n'), assumed=BO if n == 'MF' else '', ways='rcJ')
# ---- 394 T1276 x CHAIN (306): the program which is chained begins with its own first values behind the record
case('394', F(P('M', LONG, '    MOVE ALL "x" TO LONGER\n    CHAIN "S".\n') + P('S', LONG, '    IF LONGER = "AB12" AND LONGER(5:2) = SPACES\n        DISPLAY "SPACES" ELSE DISPLAY "OTHER" END-IF\n    GOBACK.\n')), exp=ok('SPACES\n'), J=bad('not supported in Java: CHAIN is not executed yet'), assumed=PN, ways='rcJ')
# ---- 396 a site on UNIX: COBOL Server 2.3J on UNIX, Shift_JIS, two sources, one found by the name of its file: all four certain tasks beside those of 307 and 308
SITE = '--dialect MF:VC-2.3-U2 --encoding Shift_JIS --directives NOTRUNC --rules unix-mf.toml --preprocess'
M396 = P('M', '    COPY GOODS.\n01 T.\n   05 E PIC X OCCURS 9 INDEXED BY IX.\n01 TT.\n   05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.\n01 N PIC 9.\n', '    SET JX TO 3\n    SET TI(1) TO JX\n    SET JX TO 2\n    SET TI(3) TO JX\n    SET JX TO 1\n    SET JX IX TO TI(JX)\n    SET N TO IX\n    OPEN OUTPUT L\n    WRITE LR FROM LINE-1\n    CALL "PRICES" USING PRICE\n    WRITE LR FROM LINE-1\n    CLOSE L\n    DISPLAY N\n    STOP RUN.\n', env='    SELECT L ASSIGN TO "list.dat ".\n', fs='FD L.\n01 LR PIC X(10).\n')
S396 = {'M.cbl': F(M396).encode('cp932'), 'PRICES.cbl': F(P('PRICE-OF', '', '    MOVE 120 TO P\n    GOBACK.\n', link='01 P PIC 9(4).\n', using=' USING P')).encode('cp932')}
case('396', S396, SITE, files={**UX, 'GOODS.cpy': F('01 GOODS PIC X(6) VALUE "りんご".\n01 LINE-1 REDEFINES GOODS.\n   05 LN PIC X(6).\n   05 PRICE PIC 9(4).').encode('cp932')}, exp=ok('3\n', files={'list.dat': 'りんご    りんご0120'.encode('cp932').decode('latin1')}, absent=['list.dat ']), assumed=BO if 'T1150' in HAS else BO + ', ' + PN, notes=HELD + ' N- N+', ways='rcJk', k=told(no=['problem: ', 'uncertain: ']))
# ==== the examples of the guide, as they stand on the pages ====
# ---- 397 move-subscripts.md, SET: shows 3, GC 2; the remedy shows 2 with every dialect
STT = guide('move-subscripts.md', 'PROGRAM-ID. STT.')
TWO = swapped(STT, '           SET JX IX TO TI(JX)\n', guide('move-subscripts.md', 'SET IX TO TI(JX)\n'))
for o, n, w in ((MF, 'MF', 'rcJ'), (IBM, 'IBM', 'rcJ'), ('--dialect ISO:1985', 'ISO', 'rcJ'), ('--dialect RM', 'RM', 'rc'), ('--dialect HITACHI --unspecified URR070=unguaranteed', 'HIT', 'rcJ'), (GC, 'GC', 'rcJB')):
    e = dict(err='URR070') if n == 'HIT' else {}; a = {'MF': BO, 'RM': BO, 'HIT': 'run.data-without-value'}.get(n, '')
    case('397-' + n, STT, o, exp=ok('2\n' if n == 'GC' else '3\n', **e), assumed=a, notes='N- N+' if n == 'GC' else HELD + ' N- N+', ways=w)
    case('397-remedy-' + n, TWO, o, exp=ok('2\n', **e), assumed=a, notes='N- N+', ways=w)
# ---- 398 overlapping-operands.md, SET: stops; with a storage of its own and with the point accepted it shows ABCDEFGH
T1, T2 = guide('overlapping-operands.md', 'PROGRAM-ID. TWO-NAMES.'), guide('overlapping-operands.md', 'PROGRAM-ID. TWO-NAMES.', 1)
M398 = guide('overlapping-operands.md', 'SET with WHERE-IT-IS').strip('\n')
for o, n in ((MF, 'MF'), (IBM, 'IBM')):
    a = BO if n == 'MF' else ''
    case('398-' + n, T1, o, exp=stop(M398), assumed=a, ways='rcJ'); case('398-remedy-' + n, T2, o, exp=ok('ABCDEFGH\n'), assumed=a, ways='rcJ')
    case('398-accepted-' + n, T1, o + ' --unspecified URR061=unguaranteed', exp=ok('ABCDEFGH\n', err='URR061'), assumed=a, ways='rcJ')
# ---- 399 other-results.md, what is behind a record of data
BEH = guide('other-results.md', 'PROGRAM-ID. BEHIND.')
for o, n, t, w in ((MF, 'MF', 'SPACES', 'rcJ'), (IBM, 'IBM', 'LOW-VALUES', 'rcJ'), (GC, 'GC', 'LOW-VALUES', 'rcJB'), (MF + ' --directives DEFAULTBYTE"0"', 'byte', 'LOW-VALUES', 'rcJ')): case('399-' + n, BEH, o, exp=ok(t + '\n'), ways=w)
case('399-remedy', swapped(BEH, 'PROCEDURE DIVISION.\n', 'PROCEDURE DIVISION.\n           MOVE LOW-VALUES TO LONGER(5:2)\n'), exp=ok('LOW-VALUES\n'), ways='rcJ')
# ---- 400 other-results.md, spaces at the end of a file name: the file of an older translation, before and after the mv of the page, and beside an o.dat
S400 = F(P('M', '01 S PIC XX.\n', '    OPEN INPUT F\n    DISPLAY S\n    IF S = "00" READ F DISPLAY R CLOSE F END-IF\n    GOBACK.\n', env='    SELECT F ASSIGN TO "o.dat " FILE STATUS S.\n', fs=R4))
MV = guide('other-results.md', "mv -n 'o.dat ' o.dat")
for o, n in ((MF, 'MF'), (IBM, 'IBM'), (GC, 'GC')):
    case('400-before-' + n, S400, o, files={'o.dat ': 'ABCD'}, exp=ok('35\n', files={'o.dat ': 'ABCD'}, absent=['o.dat']), ways='rJ')
    case('400-after-' + n, S400, o, files={'o.dat ': 'ABCD'}, pre=MV, exp=ok('00\nABCD\n', files={'o.dat': 'ABCD'}, absent=['o.dat ']), ways='rcJ')
    case('400-both-' + n, S400, o, files={'o.dat ': 'ABCD', 'o.dat': 'WXYZ'}, pre=MV, exp=ok('00\nWXYZ\n', files={'o.dat': 'WXYZ', 'o.dat ': 'ABCD'}), ways='rJ')
# ---- 401 T1178 x T1144 (308): one copybook with a mistake, copied by a function of the user and by the program: told once
S401 = SHOW.replace('01 P PIC 9(4).', '01 P\n    COPY PART.') + P('M', '01 X\n    COPY PART.\n01 Y PIC 9(4).\n', '    MOVE 5 TO X\n    MOVE SHOW (X) TO Y\n    DISPLAY Y\n    STOP RUN.\n', repo='SHOW')
case('401-mistake', F(S401), MF + ' --preprocess', files={'PART.cpy': F('PIC 9(4) VALU 1.')}, exp=bad(['PART.cpy:1:22: not understood: 1', 'the length of P is not known: part of this entry was not understood', 'the length of X is not known: part of this entry was not understood', 'P, as it does not have storage of its own, nor is it a parameter', 'X, as it does not have storage of its own, nor is it a parameter']), k=dict(told('PART.cpy:1:22: problem: not understood: 1'), code=1, once='problem: not understood'), ways='rcJk')
case('401-right', F(S401), MF + ' --preprocess', files={'PART.cpy': F('PIC 9(4).')}, exp=ok('ACTIVATED 0005\n0005\n'), J=bad(NOJ('SHOW')), assumed=BO, ways='rcJ')

# ==== the expected ones: each group is asked only with WITH ====
# ---- 402 T1268 x T1156, graph of format 29: what a statement does with its items (docs/ai/graph-export/README.md, the table of format 29)
case('402', F(P('M', '01 A PIC X(6) VALUE "abc".\n01 N PIC 9(4).\n01 T.\n   05 E PIC X OCCURS 9 INDEXED BY IX.\n01 TT.\n   05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.\n', '    SET N TO LENGTH OF A\n    DISPLAY N\n    SET JX TO 1\n    SET TI(1) TO JX\n    SET JX IX TO TI(JX)\n    GOBACK.\n')), needs='T1268', ways='G', G=graph(uses={'SET N TO': ['length:A', 'write:N']}))
# ---- 403 T1268: a base layer of format 28 is refused, and no upper layer is written
case('403', S391, IBM + ' --preprocess', needs='T1268', files={'PART.cpy': F('PIC X(6).')}, ways='I', I=dict(bad(f'base manifest is format 28, this cobaltite writes format {FORMAT}: write a new base layer with analyze -o', no=['GRAPH WRITTEN'], code=3), old_base=28))
# ---- 404 T1268 x T1178: text which is skipped in a statement is told by the graph as form, and that in a data entry by check; neither takes the place of the other
S404 = F(P('M', '01 A PIC X(4) VALUE "ab".\n01 N PIC X(4).\n01 B PIC X(4).\n', '    MOVE A TO N B 5 B.\n    GOBACK.\n'))
case('404', S404, needs='T1268', ways='kG', k=told(no='not understood'), G=graph(unknown={'MOVE A': ['form']}))
# ---- 405 T1150 T1286 x T1223 (307) x CANCEL: on UNIX the names count as they are written, by default, for a program and for one which is found by its file
KEEPS = P('sub', '01 C PIC 9 VALUE 0.\n', '    ADD 1 TO C\n    DISPLAY "sub " C\n    GOBACK.\n')
S405 = {'M.cbl': F(P('M', '', '    CALL "sub"\n    CANCEL "SUB"\n    CALL "sub" ON EXCEPTION DISPLAY "none" END-CALL\n    CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL\n    CANCEL "sub"\n    CALL "sub"\n    CALL "Rates" ON EXCEPTION DISPLAY "none" END-CALL\n    CALL "RATES" ON EXCEPTION DISPLAY "none" END-CALL\n    STOP RUN.\n') + KEEPS), 'Rates.cbl': F(P('rate-of', '', '    DISPLAY "rates"\n    GOBACK.\n'))}
E405 = 'sub 1\nsub 2\nnone\nsub 1\nrates\nnone\n'
case('405', S405, MU, needs='T1150', files=UX, exp=ok(E405), notes='SUB~ sub! SUB? rate-of! RATES? C+', ways='rcJ')
case('405-level', S405, '--dialect MF:VC-2.3-U2 --rules unix-mf.toml', needs='T1150', files=UX, exp=ok(E405), notes='SUB~ sub! SUB? rate-of! RATES? C+', ways='rcJ')
case('405-nocase', S405, MU + ' --directives NOCASE', needs='T1150', files=UX, exp=ok('sub 1\nsub 1\nsub 2\nsub 1\nnone\nnone\n'), notes='SUB! SUB! Rates? RATES? C+', ways='rcJ')
case('405-graph', {**S405, 'M.cbl': S405['M.cbl'].replace('       IDENT', '      $SET CASE\n       IDENT', 1), 'Rates.cbl': S405['Rates.cbl'].replace('       IDENT', '      $SET CASE\n       IDENT', 1)}, needs='T1150', ways='G', G=graph('M//#1 > SUB', 'M//#3 > SUB', 'M//#8 > SUB', 'M//#9 > RATE-OF'))
# ---- 406 T1150, the guide: SMALL and CAPITALS
case('406-small', guide('program-names.md', 'CALL "SUB" ON EXCEPTION DISPLAY "none"') if 'T1150' in HAS else '', needs='T1150', exp=ok('sub\nnone\n'), notes='sub! SUB?', ways='rcJ')
DEFT = guide('program-names.md', 'CALL "s" ON EXCEPTION DISPLAY "NONE"') if 'T1150' in HAS else ''
for f, e, nn in (('unix', 'NONE\nDONE\n', 's?'), ('windows', 'IN S\nDONE\n', 'S!')): case('406-default-' + f, DEFT, MF + f' --rules {f}.toml', needs='T1150', files={f + '.toml': guide('program-names.md', f'platform = "{f}"')} if 'T1150' in HAS else {}, exp=ok(e), notes=nn, ways='rcJ')
# ---- 407 T1277 x T1178: a VARCHAR of level 49 with JUSTIFIED, which comes with EXEC SQL INCLUDE (Pro*COBOL does not read COPY): refused up to 11.2, taken from 12.1 on; the REDEFINES of the guide
def c407(remedy): return F(P('M', 'EXEC SQL INCLUDE SQLCA END-EXEC.\nEXEC SQL INCLUDE TEXT49 END-EXEC.\n' + ('01 A-SQL REDEFINES A.\n   49 A-SQL-LEN PIC S9(4) COMP.\n   49 A-SQL-TXT PIC X(5).\n' if remedy else '') + '01 L PIC 9(4).\n', '    MOVE ALL "Z" TO A-TXT\n    EXEC SQL SELECT ENAME INTO :' + ('A-SQL' if remedy else 'A') + ' FROM EMP\n        END-EXEC\n    MOVE A-LEN TO L\n    DISPLAY "[" A-TXT "]" L\n    GOBACK.\n'))
V49 = F('01 A.\n   49 A-LEN PIC S9(4) COMP.\n   49 A-TXT PIC X(5) JUSTIFIED RIGHT.')
def t407(n): return f'format = 1\n[[sql]]\nstatement = "SELECT ENAME INTO :{n} FROM EMP"\nrows = [["AB"]]\n'
O49 = ' --preprocess --precompiler-option VARCHAR=YES --sql oracle:'
PCB = 'A-TXT OF A cannot be a host variable of Pro*COBOL 11.2 in SELECT, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on)'
for o, n in ((MF, 'MF'), (IBM, 'IBM')):
    case('407-11.2-' + n, c407(False), o + O49 + '11.2', needs='T1277', files={'TEXT49.cpy': V49}, toml=t407('A'), exp=bad(PCB), K=dict(bad(PCB), by=['compile', 'java', 'run']), ways='rcJK')
    case('407-remedy-' + n, c407(True), o + O49 + '11.2', needs='T1277', files={'TEXT49.cpy': V49}, toml=t407('A-SQL'), exp=ok('[AB   ]0002\n'), notes='L- L+', K=ok(), ways='rcJK')
    case('407-12.1-' + n, c407(False), o + O49 + '12.1', needs='T1277', files={'TEXT49.cpy': V49}, toml=t407('A'), exp=ok('[AB   ]0002\n'), notes='L-', K=ok(), ways='rcJK')
# ---- 409 T1265: the guide: a program and its copy with one PROGRAM-ID; the order of the files does not matter; then the copy first, and the CANCEL of the remedy
if 'T1265' in HAS:
    ST, RA = guide('program-names.md', 'PROGRAM-ID. START-RATES.'), guide('program-names.md', 'DISPLAY "rates"')
    OLD = swapped(RA, 'DISPLAY "rates"', 'DISPLAY "old rates"'); M409 = guide('program-names.md', 'CALL of RATES, the program of the file RATES').strip('\n')
    def c409(a, *order): s = {'START.cbl': swapped(ST, '           CALL "RATES"\n', a + '           CALL "RATES"\n'), 'RATES.cbl': RA, 'RATES-OLD.cbl': OLD}; return {n: s[n] for n in ('START.cbl', *order)}
    CO = '           CALL "RATES-OLD"\n'
    case('409-new', c409('', 'RATES.cbl', 'RATES-OLD.cbl'), needs='T1265', exp=ok('rates\n'), assumed=PN, ways='rcJG', G=graph('START-RATES//#1 > RATES@src/RATES.cbl'))
    case('409-order', c409('', 'RATES-OLD.cbl', 'RATES.cbl'), needs='T1265', exp=ok('rates\n'), assumed=PN, ways='rcJ')
    case('409-copy', c409(CO, 'RATES.cbl', 'RATES-OLD.cbl'), needs='T1265', exp=stop(M409, out='old rates\n'), assumed=PN, ways='rcJ')
    case('409-cancel', c409(CO + '           CANCEL "RATES-OLD"\n', 'RATES.cbl', 'RATES-OLD.cbl'), needs='T1265', exp=ok('old rates\nrates\n'), assumed=PN, ways='rcJ')
# ---- 410 T1278 x T1223 (307) x T1178: a program prototype beside a program in another file: a CALL which fits runs, one with an argument too many is refused before anything runs
PROTO = 'IDENTIFICATION DIVISION.\nPROGRAM-ID. P1 IS PROTOTYPE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X(4).\nPROCEDURE DIVISION USING X.\nEND PROGRAM P1.\n'
def c410(args): return {'M.cbl': F(PROTO + P('M', '01 A PIC X(4) VALUE "abcd".\n01 B PIC X(4).\n', f'    DISPLAY "M"\n    CALL "P1" USING {args}\n    STOP RUN.\n')), 'P1.cbl': F(P('P1', '', '    DISPLAY X\n    GOBACK.\n', link='01 X PIC X(4).\n', using=' USING X'))}
case('410-fits', c410('A'), needs='T1278', exp=ok('M\nabcd\n'), assumed=PN, ways='rcJK', K=ok())
UCA030 = 'the CALL of P1 does not fit its program prototype: it has 2 arguments, but its prototype has 1'
case('410-more', c410('A B'), needs='T1278', exp=bad([UCA030, 'UCA030']), ways='rcJ')
# ---- 411 T1334 (T1336) x T1318 x T1276: the last record is cut off; the file is named with a space; INTO an item which is longer than its first description
S411 = F(P('M', '01 S PIC XX.\n' + LONG, '    OPEN INPUT F\n    PERFORM 3 TIMES\n        READ F INTO LONGER AT END DISPLAY "end" END-READ\n        DISPLAY S " " LONGER\n    END-PERFORM\n    CLOSE F\n    GOBACK.\n', env='    SELECT F ASSIGN TO "f.dat " FILE STATUS S.\n', fs='FD F.\n01 R PIC X(6).\n'))
for o, n, st in ((GC, 'GC', '00'), ('--dialect ISO:1985', 'ISO', '04')): case('411-' + n, S411, o, needs='T1334', files={'f.dat': 'ABCDEFgh'}, exp=ok(f'00 ABCDEF\n{st} ghCDEF\nend\n10 ghCDEF\n'), ways='rcJ' + ('B' if n == 'GC' else ''))
# ---- 412 T1334 (random, REWRITE 22): the prime key was changed after the READ to one which another record has; T0702 (308): another SELECT has the file open too, and sees the record as it was
S412 = F(P('M', '01 S PIC XX.\n', '    OPEN OUTPUT F\n    MOVE "1one" TO FR WRITE FR\n    MOVE "3two" TO FR WRITE FR\n    CLOSE F\n    OPEN I-O F\n    READ F\n    MOVE "3new" TO FR\n    REWRITE FR INVALID KEY DISPLAY "invalid" END-REWRITE\n    DISPLAY S\n    CLOSE F\n    OPEN INPUT F\n    READ F DISPLAY S " " FR\n    READ F DISPLAY S " " FR\n    CLOSE F\n    GOBACK.\n', env=IDX.format('F', 'k.dat ', 'SEQUENTIAL'), fs=fd('F')))
case('412-GC', S412, GC, needs='T1334', exp=ok('invalid\n22\n00 1one\n00 3two\n'), B=ok('invalid\n22\n00 3two\n10 3two\n'), ways='rcJB')  # cobc loses the record which was read; other-results.md tells that ours stays
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('412-' + n, S412, o, needs='T1334', exp=ok('invalid\n21\n00 1one\n00 3two\n'), ways='rcJ')
S412 = F(P('M', '01 S PIC XX.\n', '    OPEN OUTPUT F\n    MOVE "1one" TO FR WRITE FR\n    MOVE "3two" TO FR WRITE FR\n    CLOSE F\n    OPEN I-O F\n    OPEN I-O G\n    DISPLAY S\n    READ F\n    MOVE "3new" TO FR\n    REWRITE FR INVALID KEY DISPLAY "invalid" END-REWRITE\n    DISPLAY S\n    MOVE "1" TO GK\n    READ G\n    DISPLAY S " " GR\n    MOVE "1new" TO GR\n    REWRITE GR\n    DISPLAY S\n    CLOSE F\n    CLOSE G\n    OPEN INPUT F\n    READ F DISPLAY S " " FR\n    READ F DISPLAY S " " FR\n    CLOSE F\n    GOBACK.\n', env=IDX.format('F', 'k.dat ', 'SEQUENTIAL') + IDX.format('G', 'k.dat', 'DYNAMIC'), fs=fd('F') + fd('G')))
for o, n, st in ((GC, 'GC', '22'), (IBM, 'IBM', '21')): case('412-two-' + n, S412, o, needs='T1334', exp=ok(f'00\ninvalid\n{st}\n00 1one\n00\n00 1new\n00 3two\n'), ways='rcJ')
# ---- 413 T1334 (T1291) x T1276: a number with a separate sign behind the first description: spaces are no sign, so the DISPLAY ends the run, in Java too
def c413(b): return F(P('M', '01 A PIC X(4) VALUE "abcd".\n01 R REDEFINES A.\n   05 R1 PIC X(4).\n   05 N PIC S9(3) SIGN LEADING SEPARATE.\n', b + '    DISPLAY N\n    GOBACK.\n'))
case('413-spaces', c413('    MOVE "012" TO R(6:3)\n    DISPLAY "M"\n'), needs='T1334', exp=stop('error 163', out='M\n'), ways='rcJ')
case('413-given', c413('    MOVE -12 TO N\n'), needs='T1334', exp=ok('-012\n'), ways='rcJ')
S413 = F('$SET DIALECT"ENTCOBOL" CHARSET"ASCII" NOMAPNAME TRUNC\n$SET ARITHMETIC"VSC2" NOOUTDD DISPSIGN"SEP"\n' + P('M', '01 A PIC X(4) VALUE "abcd".\n01 R REDEFINES A.\n   05 R1 PIC X(4).\n   05 N PIC S9(3).\n', '    MOVE -12 TO N\n    DISPLAY N\n    GOBACK.\n'))
case('413-sep', S413, needs='T1334', exp=ok('-012\n'), ways='rcJ')
# ---- 414 T1323, the guide: BILLS: REPLACE ends with its program for IBM and Micro Focus, at the end of the source for GnuCOBOL; and the remedy
BI, BR = [guide('replace.md', 'PROGRAM-ID. BILLS.', i) if 'T1323' in HAS else '' for i in (0, 1)]
for o, n, t in ((IBM, 'IBM', 'net\nEUR\ntax\n'), (MF, 'MF', 'net\nEUR\ntax\n'), (GC, 'GC', 'net\nEUR\nduty\n')):
    a = PN if n == 'MF' else ''
    case('414-' + n, BI, o + ' --preprocess', needs='T1323', exp=ok(t), assumed=a, ways='rcJ' + ('B' if n == 'GC' else '')); case('414-remedy-' + n, BR, o + ' --preprocess', needs='T1323', exp=ok('gross\nEUR\nduty\n'), assumed=a, ways='rcJ' + ('B' if n == 'GC' else ''))
# ---- 415 T1323 x T1178: the REPLACE which puts VALU right ends with the first program: in the second one it is a mistake, and an error of check
S415 = F('REPLACE ==VALU== BY ==VALUE==.\n' + P('M', '01 N PIC X(4) VALU "A".\n', '    DISPLAY N\n    CALL "S"\n    STOP RUN.\n') + P('S', '01 N2 PIC X(4) VALU "B".\n', '    DISPLAY N2\n    GOBACK.\n'))
L415 = line(S415, 'N2 PIC')
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('415-' + n, S415, o + ' --preprocess', needs='T1323', exp=bad([f'M.cbl:{L415}:28: not understood: "B"', 'the length of N2 is not known', 'N2, as it does not have storage']), k=dict(told(f'M.cbl:{L415}:28: problem: not understood: "B"', no='understood: "A"'), code=1), ways='rcJk')
case('415-GC', S415, GC + ' --preprocess', needs='T1323', exp=ok('A   \nB   \n'), k=told(no='not understood'), ways='rcJkB')
# ---- 416 T1331 x T1178: a mistake in one branch of >>IF __unix: with the platform it counts only on that one; without, the source is refused and check is uncertain
S416 = F(P('M', '>>IF __unix DEFINED\n01 N PIC X(4) VALUE "unix".\n>>ELSE\n01 N PIC X(4) VALU "wind".\n>>END-IF\n', '    DISPLAY N\n    GOBACK.\n'))
WX = {'windows-mf.toml': UX['unix-mf.toml'].replace('unix', 'windows')}; MW = MF + ' --rules windows-mf.toml'
NOPL = 'not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles'
case('416-unix', S416, MU, needs='T1331', files=UX, exp=ok('unix\n'), k=told(no=['not understood', 'uncertain']), ways='rcJk')
case('416-define', S416, MF + ' --define __unix', needs='T1331', exp=ok('unix\n'), ways='rcJ')
case('416-windows', S416, MW, needs='T1331', files=WX, exp=bad(['not understood: "wind"', 'the length of N is not known', 'N, as it does not have storage']), k=dict(told('problem: not understood: "wind"'), code=1), ways='rcJk')
case('416-none', S416, needs='T1331', exp=bad(NOPL), k=told(['uncertain: ', NOPL.replace('not supported: ', ''), 'the branch for Windows was not checked'], no='problem: '), ways='rcJk')
# ---- 417 T1331 x T1150: one platform for both: the branch of UNIX, and the names as they are written there
case('417', F(P('M', '', '>>IF __unix DEFINED\n    CALL "sub"\n    CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL\n>>ELSE\n    CALL "SUB"\n>>END-IF\n    STOP RUN.\n') + KEEPS), MU, needs='T1150 T1331', files=UX, exp=ok('sub 1\nnone\n'), notes='SUB? C+', ways='rcJ')
case('417-windows', F(P('M', '', '>>IF __unix DEFINED\n    CALL "sub"\n>>ELSE\n    CALL "sub"\n    CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL\n>>END-IF\n    STOP RUN.\n') + KEEPS), MW, needs='T1150 T1331', files=WX, exp=ok('sub 1\nsub 2\n'), notes='SUB! C+', ways='rcJ')
# ---- 418 T1228, the guide: AFTERWD of IBM and NOVAR of Micro Focus, and what they show with the remedy
if 'T1228' in HAS:
    AW, NV = guide('other-results.md', 'PROGRAM-ID. AFTERWD.'), guide('other-results.md', 'program-id. NOVAR.')
    case('418-IBM', AW, IBM, needs='T1228', exp=stop('R is used, but READ left it undefined', out='READ AB|\n'), notes='LEN+ OTHER~', ways='rcJ')
    LASTD = "           DISPLAY 'ALL  ' R '|'\n"
    case('418-IBM-remedy', swapped(AW, "           CANCEL 'OTHER'\n", guide('other-results.md', 'IF LEN < 12 MOVE SPACES TO R(LEN + 1:) END-IF') + "           CANCEL 'OTHER'\n"), IBM, needs='T1228', exp=ok('READ AB|\nALL  AB          |\n'), notes='LEN+ OTHER~', ways='rcJ')
    # INITIALIZE leaves the FILLER as it was: the use is told and goes on; with MOVE SPACES before it nothing is told
    case('418-IBM-initialize', swapped(AW, LASTD, '           INITIALIZE R\n' + LASTD), IBM, needs='T1228', exp=ok('READ AB|\nALL              |\n', err=guide('other-results.md', 'warning: R is used, with bytes which INITIALIZE of R left as they were').strip('\n').split('warning: ')[-1]), notes='LEN+ OTHER~', ways='rcJ')
    case('418-IBM-spaces', swapped(AW, LASTD, '           MOVE SPACES TO R\n           INITIALIZE R\n' + LASTD), IBM, needs='T1228', exp=ok('READ AB|\nALL              |\n'), notes='LEN+ OTHER~', ways='rcJ')
    case('418-MF', NV, MF, fmt='FREE', needs='T1228', exp=stop('G is used, but ACCEPT ... FROM ENVIRONMENT left it undefined'), assumed=PN, J=bad('not supported in Java: the arguments, the command line and the values of environment variables'), ways='rcJ')
    case('418-MF-remedy', swapped(NV, 'accept g from environment vn\n', guide('other-results.md', 'on exception move "none" to g')), MF, fmt='FREE', needs='T1228', exp=ok('none\n'), assumed=PN, J=bad('not supported in Java: the arguments, the command line and the values of environment variables'), ways='rcJ')
# ---- 419 T1228 x T1276: ACCEPT leaves the first description undefined, not what lies behind it; CANCEL gives neither a value
def c419(b): return F(P('M', LONG + '01 VN PIC X(8) VALUE "NOPE_309".\n', '    ACCEPT PRODUCT FROM ENVIRONMENT VN\n    CANCEL "OTHER"\n    IF LONGER(5:2) = SPACES DISPLAY "SPACES" END-IF\n' + b + '    DISPLAY LONGER "|"\n    GOBACK.\n'))
case('419', c419(''), needs='T1228', exp=stop('LONGER is used, but ACCEPT ... FROM ENVIRONMENT left it undefined', out='SPACES\n'), assumed=PN, J=bad('not supported in Java: the arguments, the command line and the values of environment variables'), ways='rcJ')
case('419-given', c419('    MOVE "none" TO PRODUCT\n'), needs='T1228', exp=ok('SPACES\nnone  |\n'), assumed=PN, J=bad('not supported in Java: the arguments, the command line and the values of environment variables'), ways='rcJ')
# ---- 421 T1309 (T1310) x T1318: the guide: two objects have two files; the names of the files get a space at their end from the program
if 'T1309' in HAS:
    TW = guide('other-results.md', 'PROGRAM-ID. Twofiles.'); TO = guide('other-results.md', 'OPEN one.dat 00')
    FTW = {'one.dat': 'first\n', 'two.dat': 'second\n'}
    # the page does not say yet that a file of lines needs the platform
    case('421', TW, MU, files=UX, fmt='FREE', needs='T1309', exp=ok(TO, files=FTW), assumed=BO, ways='rcJ')
    ONE = swapped(swapped(TW, 'FD G.\n', 'FD G EXTERNAL.\n'), 'ASSIGN TO G-NAME\n', 'ASSIGN TO "one.dat "\n')
    case('421-external', ONE, MU, files=UX, fmt='FREE', needs='T1309', exp=ok(TO.replace('OPEN two.dat 00', 'OPEN two.dat 41').replace('CLOSE two.dat 00', 'CLOSE two.dat 42'), files={'one.dat': 'first\nsecond\n'}, absent=['one.dat ', 'two.dat']), assumed=BO, ways='rcJ')
# ---- 422 T1309 x T1156: MOVE of a pointer does what SET does, so it stops where the two share storage; between two storages it runs
def c422(to): return F(P('M', '01 X PIC X(4) VALUE "ABCD".\n01 P1 USAGE POINTER.\n01 P2 REDEFINES P1 USAGE POINTER.\n01 P3 USAGE POINTER.\n', f'    MOVE ADDRESS OF X TO P1\n    MOVE P1 TO {to}\n    MOVE {to} TO ADDRESS OF L\n    DISPLAY L\n    GOBACK.\n', link='01 L PIC X(4).\n'))
case('422-own', c422('P3'), needs='T1309', exp=ok('ABCD\n'), assumed=BO, ways='rcJ')
case('422-shared', c422('P2'), needs='T1309', exp=stop(['P1 and P2, which share storage, as the manual calls the result undefined']), assumed=BO, k=told('P1 and P2'), ways='rcJk')
# ---- 423 T1369 T1305 x T1276: CHAIN moves the longer item with what lies behind it; the guide: BINARY-LONG stops, and the item between
CHJ = bad('not supported in Java: CHAIN is not executed yet')
case('423', F(P('M', LONG, '    CHAIN "S" USING LONGER.\n') + P('S', '', '    DISPLAY "[" G "]"\n    GOBACK.\n', link='01 G.\n   05 G1 PIC X(4).\n   05 G2 PIC X(3).\n', using=' USING G')), needs='T1369', exp=ok('[AB12   ]\n'), J=CHJ, assumed=PN, ways='rcJ')
if 'T1369' in HAS:
    C1, C2 = guide('calls.md', '01 A BINARY-LONG VALUE -12.\nPROCEDURE'), guide('calls.md', '01 A BINARY-LONG VALUE -12.\n01 E')
    BL = 'A cannot be moved to P: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)'
    case('423-binary', C1, MF, fmt='FREE', needs='T1369', exp=stop(BL), J=CHJ, assumed=BO + ', ' + PN, ways='rcJ'); case('423-remedy', C2, MF, fmt='FREE', needs='T1369', exp=ok('[0000000012  ]\n'), J=CHJ, assumed=BO + ', ' + PN, ways='rcJ')
# ---- 424 T1369: move.md: a level 66 of several items is a group; GnuCOBOL takes it as alphanumeric
    L66 = guide('move.md', '66 a renames b thru c.')
    for o, n in ((MF, 'MF'), (IBM, 'IBM'), ('--dialect ISO:1985', 'ISO')): case('424-' + n, L66, o, fmt='FREE', needs='T1369', exp=ok('[123  ]\n[00123]\n'), ways='rcJ')
    case('424-GC', L66, GC, fmt='FREE', needs='T1369', exp=ok('[00123]\n[00123]\n'), notes='N- N-', ways='rcJB')
# ---- 425 T1369 x T1150: CHAIN finds the program by the letters which are written, on UNIX
case('425', F(P('M', '01 A PIC X(3) VALUE "abc".\n', '    CHAIN "next-one" USING A.\n') + P('next-one', '', '    DISPLAY "[" P "]"\n    GOBACK.\n', link='01 P PIC X(5).\n', using=' USING P')), MU, needs='T1150 T1369', files=UX, exp=ok('[abc  ]\n'), J=CHJ, ways='rcJ')

# ==== part 2: T1316 (and T1277: 407 above): text which EXEC SQL INCLUDE copies in ====
INC = lambda n: f'    EXEC SQL INCLUDE {n} END-EXEC.\n'
SQ = ' --preprocess --sql oracle'
# ---- 430 T1316 x T1178: one member with a mistake for two programs of a source: told once, and `copy` names the statement which brought it first, COPY or INCLUDE
def c430(first): return F(P('M', first + '\n', '    MOVE "ab" TO N\n    CALL "S"\n    STOP RUN.\n') + P('S', 'EXEC SQL INCLUDE ENTRYN END-EXEC.\n', '    MOVE "cd" TO N\n    DISPLAY N\n    GOBACK.\n'))
for n, first in (('include', 'EXEC SQL INCLUDE ENTRYN END-EXEC.'), ('copy', 'COPY ENTRYN.')):
    case('430-' + n, c430(first), MF + SQ, needs='T1316', files={'ENTRYN.cpy': F('01 N PIC X(4) VALU "A".')}, exp=bad(['ENTRYN.cpy:1:27: not understood: "A"', 'the length of N is not known: part of this entry was not understood', 'N, as it does not have storage of its own, nor is it a parameter']), k=dict(told('ENTRYN.cpy:1:27: problem: not understood: "A"'), code=1, once='problem: not understood'), K=dict(bad('not understood: "A"'), by=['compile', 'java', 'run'], copied=[line(c430(first), first)]), ways='rcJkK')
# ---- 431 T1316 x T1268: the graph of format 29: a statement of a member which is copied in twice: each has `form` and the line of its own INCLUDE; the member is changed, and --base is the whole graph
S431 = F(P('M', '01 A PIC X(4) VALUE "ab".\n01 N PIC X(4).\n01 B PIC X(4).\n01 L PIC 9(4).\n', '    COPY TWOS.\n' + INC('TWOS') + INC('TWOS') + '    GOBACK.\n'))
L431 = [[line(S431, 'COPY TWOS')], [line(S431, 'INCLUDE TWOS')], [line(S431, 'INCLUDE TWOS', 2)]]
TWOS = F('    MOVE A TO N B 5 B.\n    SET L TO LENGTH OF A.')
case('431', S431, MF + ' --preprocess', needs='T1268 T1316', files={'TWOS.cpy': TWOS}, after={'../TWOS.cpy': F('    MOVE A TO N B.\n    SET L TO LENGTH OF A.')}, ways='GI', I=dict(told('SAME AS WHOLE'), calls=[]), G=graph(unknown={'MOVE A': ['form']}, uses={'SET L TO': ['length:A', 'write:L']}, copies={'MOVE A': L431, 'SET L TO': L431}))
# ---- 432 T1316 x T1277: the VARCHAR with JUSTIFIED is in one member, the SELECT in another which is copied in twice
S432 = F(P('M', 'EXEC SQL INCLUDE SQLCA END-EXEC.\nEXEC SQL INCLUDE TEXT49 END-EXEC.\n', '    MOVE ALL "Z" TO A-TXT\n    DISPLAY "M".\n' + INC('GETIT') + '    MOVE ALL "Y" TO A-TXT.\n' + INC('GETIT') + '    GOBACK.\n'))
G432 = F('    EXEC SQL SELECT ENAME INTO :A FROM EMP END-EXEC.\n    DISPLAY "[" A-TXT "]".')
T432 = t407('A') + t407('A').replace('format = 1\n', '')
F432 = {'TEXT49.cpy': V49, 'GETIT.cpy': G432}
case('432-12.1', S432, MF + O49 + '12.1', needs='T1277 T1316', files=F432, toml=T432, exp=ok('M\n[AB   ]\n[AB   ]\n'), K=ok(), ways='rcJK')
case('432-11.2', S432, MF + O49 + '11.2', needs='T1277 T1316', files=F432, toml=T432, exp=bad('GETIT.cpy:1:40: ' + PCB), K=dict(bad(PCB), by=['compile', 'java', 'run'], copied=[line(S432, 'INCLUDE GETIT')]), ways='rcJK')
# ---- 433 T1316 x T1150: CALLs in a member which is copied in three times: the names count as they are written there
CALLS = {'CALLS.cpy': F('    CALL "sub".\n    CALL "SUB" ON EXCEPTION DISPLAY "none" END-CALL.')}
def c433(h=''): return F(h + P('M', '', '    COPY CALLS.\n' + INC('CALLS') + INC('CALLS') + '    STOP RUN.\n') + KEEPS)
case('433', c433(), MU + SQ, needs='T1150 T1316', files={**UX, **CALLS}, exp=ok('sub 1\nnone\nsub 2\nnone\nsub 3\nnone\n'), notes='SUB? SUB? SUB? C+', ways='rcJ')
case('433-graph', c433('$SET CASE\n'), needs='T1150 T1316', files=CALLS, ways='G', G=graph('M//#1 > SUB', 'M//#4 > SUB', 'M//#7 > SUB', copies={'CALL "SUB"': [[line(c433('$SET CASE\n'), 'COPY CALLS')], [line(c433('$SET CASE\n'), 'INCLUDE CALLS')], [line(c433('$SET CASE\n'), 'INCLUDE CALLS', 2)]]}))
# ---- 434 T1316 x T1156: a SET which keeps its sender is copied in twice: each keeps its own
ADV = {'ADV.cpy': F('    SET JX IX TO TI(JX).\n    SET N TO IX.\n    DISPLAY N.')}
S434 = F(P('M', '01 T.\n   05 E PIC X OCCURS 9 INDEXED BY IX.\n01 TT.\n   05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.\n01 N PIC 9.\n', '    SET JX TO 2\n    SET TI(1) TO JX\n    SET JX TO 3\n    SET TI(2) TO JX\n    SET JX TO 1.\n' + INC('ADV') + INC('ADV') + '    GOBACK.\n'))
for o, n in ((MF, 'MF'), (IBM, 'IBM')): case('434-' + n, S434, o + SQ, needs='T1316', files=ADV, exp=ok('2\n3\n'), assumed=BO if n == 'MF' else '', notes=f'{HELD} {HELD} N- N+ N- N+', ways='rcJ')
# ---- 435 T1316 x T1276 T1318: a WRITE FROM the longer item is copied in by COPY and by INCLUDE
S435 = F(P('M', LONG, '    OPEN OUTPUT F.\n    COPY PUTIT.\n' + INC('PUTIT') + '    CLOSE F.\n    DISPLAY "END".\n    GOBACK.\n', env='    SELECT F ASSIGN TO "o.dat ".\n', fs='FD F.\n01 R PIC X(6).\n'))
for o, n, tail in ((MF, 'MF', '  '), (IBM, 'IBM', '\0\0')): case('435-' + n, S435, o + SQ, needs='T1316', files={'PUTIT.cpy': F('    WRITE R FROM LONGER.')}, exp=ok('END\n', files={'o.dat': ('AB12' + tail) * 2}, absent=['o.dat ']), ways='rcJ')
# ---- 436 T1316, the guide: other-results.md, CHOICES with its three files
if 'T1316' in HAS:
    BK = {n + '.cpy': guide('other-results.md', t) for n, t in (('LINE1', 'DISPLAY "-----".'), ('ISA', '               WHEN "A"\n'), ('LAST1', 'CALL "NOWHERE".'))}
    case('436', guide('other-results.md', 'PROGRAM-ID. CHOICES.'), MF + SQ, needs='T1316', files=BK, exp=stop('there is no program "NOWHERE"', out=guide('other-results.md', '-----\n-----\nW IS A')), assumed=PN, notes='NOWHERE?', ways='rcJ')
