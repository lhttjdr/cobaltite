from ways import case, ok, bad, CASES
from cases_b306 import *
from cases2 import LEAD, CPF
from cases3 import again
# ---- 301 SET ... AS with typed pointers
TY = '01 T1 TYPEDEF.\n 05 A PIC 9.\n01 T2 TYPEDEF.\n 05 B PIC 9.\n'
WS1 = TY + '01 G2 TYPE T2.\n01 G.\n 05 P2 USAGE POINTER TO T2.\n01 P1 USAGE POINTER TO T1.\n'
B1 = 'MOVE 7 TO B OF G2\nSET P2 OF G TO ADDRESS OF G2\nSET P1 TO P2 OF G AS T1\nSET ADDRESS OF L TO P1 AS T2\nDISPLAY B OF L\nSET P1 AS T2 TO ADDRESS OF G2\nIF P1 = P2 OF G DISPLAY "eq" END-IF'
AS_ = P('M', WS1, B1, link='01 L TYPE T2.\n'); NO_ = AS_.replace(' AS T1', '').replace(' AS T2', '')
case('301', AS_, exp=ok('7\neq\n'), ways='rcJKkLG', k=ok(), K=ok(no='check.dereference.types'), L=ok(no='types must match'))
MT = 'the types must match, which AS can make them'
case('301-no-as', NO_, exp=None, ways='rcJKkL', K=bad(['check.dereference.types', MT]), k=bad(MT), L=dict(bad(MT)), note='the case tells the result of check and lint only')
case('301-program1', P('M', TY + '01 PROGRAM1 TYPE T1.\n01 P1 USAGE POINTER TO T1.\n', 'SET P1 TO ADDRESS OF PROGRAM1 AS T1\nIF P1 = ADDRESS OF PROGRAM1 DISPLAY "item" END-IF'), exp=ok('item\n'), ways='rcJKkLG', k=ok())
for n, st in (('ptr', 'EXEC CICS ADDRESS EIB(EIBP) END-EXEC\nSET ADDRESS OF E TO EIBP AS T2'), ('ptr-no-as', 'EXEC CICS ADDRESS EIB(EIBP) END-EXEC\nSET ADDRESS OF E TO EIBP'), ('addr', 'EXEC CICS ADDRESS EIB(ADDRESS OF E) END-EXEC'), ('addr-as', 'EXEC CICS ADDRESS EIB(EIBP) END-EXEC\nSET EIBP TO ADDRESS OF E AS T1')):
    s = P('M', TY + '01 EIBP USAGE POINTER TO T1.\n', st + '\nDISPLAY ID OF E', link='01 E.\n 05 ID PIC X(4).\n', stop='EXEC CICS RETURN END-EXEC.').replace(' ID ', ' IDX ')
    case(f'301-cics-{n}', s, '--dialect MF --preprocess', exp=None, ways='rcJKkLG', k=dict(ok(no=['ncomplete parse'])) if n != 'ptr-no-as' else None, note='compared with the program without AS')
# ---- 302 the float as another operand of INSPECT
for n, st in (('all', 'TALLYING C FOR ALL A'), ('leading', 'TALLYING C FOR LEADING A'), ('before', 'TALLYING C FOR CHARACTERS BEFORE A'), ('repl-by-x', 'REPLACING ALL A BY "x"'), ('repl-by-a', 'REPLACING ALL "x" BY A'), ('conv', 'CONVERTING A TO "abcdefghij"')):
    for lv in ('', '-ung'):
        case(f'302-{n}{lv}', P('M', FLOAT + '01 T PIC X(10).\n01 C PIC 9 VALUE 0.\n', f'DISPLAY "before"\nINSPECT T {st}'), '--dialect MF' + (' --unspecified URR061=unguaranteed' if lv else ''), exp=bad(XIN, no=['URR061', 'used as characters']), ways='rcJK', K=bad(XIN, no=['URR061', 'used as characters']))
for i in ('276a-MF', '276b-MF', '276b-MF-ung'): again(i, 'k' + i, 'K', over={'K': bad(XIN, no='used as characters')})
again('278b-MF', 'g278b-MF', 'G'); again('278b-HITACHI', 'g278b-HITACHI', 'G')

old301 = next(c for c in CASES if c['id'] == '301-program1')
# ---- once more with valid programs: USAGE for TYPE, and texts of the same length in REPLACING
def us(s): return s.replace('TYPE T2', 'USAGE T2').replace('TYPE T1', 'USAGE T1')
case('301x', us(AS_), exp=ok('7\neq\n'), ways='rcJKkLG', k=ok(), K=ok(no='check.dereference.types'), L=ok(no='types must match'), note='USAGE T2 for TYPE T2')
case('301x-no-as', us(NO_), exp=None, ways='rcJKkL', K=bad(['check.dereference.types', MT]), k=bad(MT), L=dict(bad(MT)))
case('301x-program1', us(old301['files']['M.cbl']), exp=ok('item\n'), ways='rcJKkLG', k=ok())
for n, st in (('repl-by-x', 'REPLACING ALL A BY "abcdefghij"'), ('repl-by-a', 'REPLACING ALL "abcdefghij" BY A')):
    for lv in ('', '-ung'):
        case(f'302x-{n}{lv}', P('M', FLOAT + '01 T PIC X(10).\n01 C PIC 9 VALUE 0.\n', f'DISPLAY "before"\nINSPECT T {st}'), '--dialect MF' + (' --unspecified URR061=unguaranteed' if lv else ''), exp=bad(XIN, no=['URR061', 'used as characters']), ways='rcJK', K=bad(XIN, no=['URR061', 'used as characters']))
CI_ = 'format = 1\n[cics]\ntransaction = "ABCD"\n'
for n, st in (('as', 'EXEC CICS ADDRESS EIB(EIBP) END-EXEC\nSET ADDRESS OF E TO EIBP AS T2'), ('no-as', 'EXEC CICS ADDRESS EIB(EIBP) END-EXEC\nSET ADDRESS OF E TO EIBP'), ('addr', 'EXEC CICS ADDRESS EIB(ADDRESS OF E) END-EXEC')):
    s = P('M', TY + '01 EIBP USAGE POINTER TO T1.\n', st + '\nDISPLAY IDX OF E', link='01 E.\n 05 FILLER PIC X(8).\n 05 IDX PIC X(4).\n', stop='EXEC CICS RETURN END-EXEC.')
    case(f'301x-cics-{n}', s, '--dialect MF --preprocess', exp=ok('ABCD\n'), J=bad(), ways='rcJ', toml=CI_, note='the transaction of the EIB through E')
