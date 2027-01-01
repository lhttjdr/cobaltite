"""The integration cases of B313 (486 to 515), by the helpers of cases309 (here anew, so that only these cases are registered)."""
from ways import case, ok, bad, stop, guide, HAS

def F(t):
    """Fixed format: a line which begins with 'D ' or '$' has that in column 7, '*' a comment; else the text begins in column 8."""
    o = []
    for l in t.strip('\n').split('\n'):
        o.append('      ' + l if l[:1] in '$*' and l else '      D' + l[1:] if l[:2] == 'D ' or l == 'D' else ('       ' + l).rstrip())
    assert all(len(x.encode('cp932')) <= 72 for x in o), [x for x in o if len(x.encode('cp932')) > 72]
    return '\n'.join(o) + '\n'

def P(name, ws='', body='', *, link='', using='', env='', fs='', end=True, debug=False, inner='', head='', repo='', kind='PROGRAM'):
    conf = ''
    if debug or repo: conf = 'CONFIGURATION SECTION.\n' + ('SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n' if debug else '') + (('REPOSITORY.\n    ' + ' '.join('FUNCTION ' + r for r in repo.split()) + '.\n') if repo else '')
    e = ('ENVIRONMENT DIVISION.\n' + conf + (('INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n' + env) if env else '')) if conf or env else ''
    d = ('FILE SECTION.\n' + fs if fs else '') + ('WORKING-STORAGE SECTION.\n' + ws if ws else '') + ('LINKAGE SECTION.\n' + link if link else '')
    return head + f'IDENTIFICATION DIVISION.\n{kind}-ID. {name}.\n' + e + ('DATA DIVISION.\n' + d if d else '') + f'PROCEDURE DIVISION{using}.\n' + body.rstrip('\n') + '\n' + inner + (f'END {kind} {name}.\n' if end else '')

told = lambda err=(), no=(): ok(None, err=err, no=no)
MF, IBM, GC = '--dialect MF', '--dialect IBM', '--dialect GC'
SEL = '    SELECT F ASSIGN TO "o.dat" ORGANIZATION SEQUENTIAL.\n'
FD = 'FD F RECORD CONTAINS KK.\n01 REC PIC X(4).\n'
FS = 'FD F RECORD CONTAINS 4.\n01 REC PIC X(4).\n'

# ---- 486 T1317 x T1328: IBM class K method BY VALUE A calls the address check, and a constant in RECORD CONTAINS
S486 = F('''identification division.
program-id. "M" recursive.
environment division.
configuration section.
repository.
class K is "K".
input-output section.
file-control.
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd f record contains kk.
    01 r pic x(4).
working-storage section.
78 kk value 4.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
procedure division.
invoke K new returning o
invoke o "m1" using by value v
move 8 to v
invoke o "m1" using by value v
open output f
move "ABCD" to r
write r
move "EFGH" to r
write r
close f
open input f
move all "z" to r
read f next at end display "end" end-read
display r "."
move all "z" to r
read f next at end display "end" end-read
display r "."
close f
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 z pic s9(9) binary value 55.
01 w pic s9(9) binary value 42.
linkage section.
01 a pic s9(9) binary.
procedure division using by value a.
if address of a = null set address of a to address of w end-if
display "A " a
display "Z " z " W " w
goback.
end method "m1".
end object.
end class K.
''')
case('486', S486, IBM, ways='r', exp=ok('A 000000007\nZ 000000055 W 000000042\nA 000000008\nZ 000000055 W 000000042\nABCD.\nEFGH.\n', files={'o.dat': 'ABCDEFGH'}))

# ---- 487 T1317 x T1351: MF recursive R with ALTER and a constant in RECORD CONTAINS writes its records and reads them back
S487 = F('''identification division.
program-id. R.
environment division.
input-output section.
file-control.
    select k0 assign to "k0.dat".
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd k0.
    01 w pic x(4).
78 kk value 4.
    fd f record contains kk.
    01 rec.
       05 recn pic 9.
       05 rect pic x(3).
working-storage section.
01 d pic 9 value 0.
local-storage section.
01 n pic 9 value 0.
01 k pic 9 value 0.
procedure division.
S0 SECTION 0.
A1.
if d = 0 open output f end-if
add 1 to d move d to n
move n to recn move " P1" to rect
write rec
PERFORM J THRU PX IF N = 1 OR N > 3 ALTER J TO PROCEED TO P2
ELSE IF N = 2 ALTER J TO PROCEED TO P3 END-IF END-IF
IF N < 3 CALL "R" END-IF
PERFORM J THRU PX
if d = 1 close f open input f
    read f next at end continue end-read
    read f next at end continue end-read
    read f next at end continue end-read
    close f stop run end-if
GOBACK.
J.
GO TO P1.
P1.
DISPLAY N " P1" GO TO PX.
P2.
DISPLAY N " P2" GO TO PX.
P3.
DISPLAY N " P3".
PX.
EXIT.
END PROGRAM R.
''')
case('487', S487, MF, ways='rcJ', exp=ok('1 P1\n2 P1\n3 P1\n3 P1\n2 P3\n1 P2\n', files={'o.dat': '1 P12 P13 P1'}), assumed='run.program-names', notes='D+')

# ---- 488 T1328 x T1351: the meeting point in Machine::enter and enter_method
# (a) MF method with LOCAL-STORAGE, recursive INVOKE SELF and ALTER, BY VALUE V
S488A = F('''$SET OOCTRL(+W)
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
CLASS-CONTROL.
 K IS CLASS "K".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 OO OBJECT REFERENCE.
01 V PIC 9.
PROCEDURE DIVISION.
INVOKE K "new" RETURNING OO
MOVE 7 TO V
INVOKE OO "m1" USING BY VALUE V
DISPLAY "END"
MOVE 8 TO V
INVOKE OO "m1" USING BY VALUE V
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
CLASS-ID. K INHERITS FROM Base.
ENVIRONMENT DIVISION.
CONFIGURATION SECTION.
CLASS-CONTROL.
 K IS CLASS "K"
 Base IS CLASS "base".
IDENTIFICATION DIVISION.
OBJECT.
DATA DIVISION.
OBJECT-STORAGE SECTION.
01 D PIC 9 VALUE 0.
PROCEDURE DIVISION.
IDENTIFICATION DIVISION.
METHOD-ID. "m1".
DATA DIVISION.
LOCAL-STORAGE SECTION.
01 N PIC 9 VALUE 0.
01 K PIC 9 VALUE 0.
LINKAGE SECTION.
01 V PIC 9.
PROCEDURE DIVISION USING BY VALUE V.
S0 SECTION 0.
A1.
ADD 1 TO D MOVE D TO N
PERFORM J THRU PX IF N = 1 OR N > 3 ALTER J TO PROCEED TO P2
ELSE IF N = 2 ALTER J TO PROCEED TO P3 END-IF END-IF
IF N < 3 INVOKE SELF "m1" USING BY VALUE V END-IF
PERFORM J THRU PX
IF N = 3 EXIT METHOD END-IF
IF N = 4 GO TO FIN END-IF
GOBACK.
J.
GO TO P1.
P1.
DISPLAY V " " N " P1" GO TO PX.
P2.
DISPLAY V " " N " P2" GO TO PX.
P3.
DISPLAY V " " N " P3".
PX.
EXIT.
FIN.
EXIT.
END METHOD "m1".
END OBJECT.
END CLASS K.
''')
case('488a', S488A, MF, ways='rc', exp=ok('7 1 P1\n7 2 P1\n7 3 P1\n7 3 P1\n7 2 P3\n7 1 P2\nEND\n8 4 P1\n8 4 P2\n'), assumed='run.byte-order')

# (b) IBM method USING BY VALUE A F (calls-2100), enters Machine::enter
S488B = F('''identification division.
program-id. "M" recursive.
environment division.
configuration section.
repository.
class K is "K".
data division.
working-storage section.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
01 f pic s9(9) binary value 1.
procedure division.
invoke K new returning o
invoke o "m1" using by value v f
move 8 to v move 2 to f
invoke o "m1" using by value v f
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 z pic s9(9) binary value 55.
01 w pic s9(9) binary value 42.
01 q usage pointer.
linkage section.
01 a pic s9(9) binary.
01 f pic s9(9) binary.
procedure division using by value a f.
display "in " a
if f = 1 set address of a to address of w end-if
display "A " a
display "Z " z " W " w
goback.
end method "m1".
end object.
end class K.
''')
case('488b', S488B, IBM, ways='r', exp=ok('in 000000007\nA 000000042\nZ 000000055 W 000000042\nin 000000008\nA 000000008\nZ 000000055 W 000000042\n'))

# ---- 489 T1317 x T1351: MF contained program R with ALTER and EXTERNAL file with the constant
S489 = F('''identification division.
program-id. m.
environment division.
input-output section.
file-control.
    select k0 assign to "k0.dat".
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd k0.
    01 w pic x(4).
78 k4 value 4.
    fd f external record contains k4.
    01 r pic x(4).
working-storage section.
procedure division.
open output f
call "r"
close f
open input f
read f next at end display "end" end-read
display r
read f next at end display "end" end-read
display r
read f next at end display "end" end-read
display r
read f next at end display "end" end-read
display r
close f
stop run.
end program m.
identification division.
program-id. r.
environment division.
input-output section.
file-control.
    select k0 assign to "k0.dat".
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd k0.
    01 w pic x(4).
78 kk value 4.
    fd f external record contains kk.
    01 rec.
       05 recn pic 9.
       05 rect pic x(3).
working-storage section.
01 d pic 9 value 0.
local-storage section.
01 n pic 9 value 0.
procedure division.
add 1 to d move d to n
perform j thru px
if n = 1 or n > 2 alter j to proceed to p2
else if n = 2 alter j to proceed to p3 end-if end-if
if n < 2 call "r" end-if
perform j thru px
if d = 1 add 100 to d end-if
goback.
j.
go to p1.
p1.
move n to recn move " P1" to rect
write rec
go to px.
p2.
move n to recn move " P2" to rect
write rec
go to px.
p3.
move n to recn move " P3" to rect
write rec.
px.
exit.
end program r.
''')
case('489', S489, MF, ways='rcJ', exp=ok('1 P1\n2 P1\n2 P3\n1 P2\n', files={'o.dat': '1 P12 P12 P31 P2'}), assumed='run.program-names', notes='D+ D+')

# ---- 490 T1317 x T1351: IBM S1 and S2 without RECURSIVE with ALTER, called twice, each writing a record with the constant
def s490q():
    return F('''identification division.
program-id. q.
environment division.
input-output section.
file-control.
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd f record contains kk.
    01 r pic x(4).
working-storage section.
78 kk value 4.
procedure division.
open output f
close f
call "s1" call "s1"
call "s2" call "s2"
open input f
read f next at end display "end" end-read
display r
read f next at end display "end" end-read
display r
read f next at end display "end" end-read
display r
read f next at end display "end" end-read
display r
close f
stop run.
end program q.
identification division.
program-id. s1.
environment division.
input-output section.
file-control.
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd f record contains kk.
    01 r pic x(4).
working-storage section.
78 kk value 4.
procedure division.
j1.
go to p1.
p1.
open extend f move "A P1" to r write r close f
alter j1 to proceed to p2 goback.
p2.
open extend f move "A P2" to r write r close f goback.
end program s1.
identification division.
program-id. s2.
environment division.
input-output section.
file-control.
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd f record contains kk.
    01 r pic x(4).
working-storage section.
78 kk value 4.
procedure division.
j2.
go to q1.
q1.
open extend f move "B P1" to r write r close f
alter j2 to proceed to q2 goback.
q2.
open extend f move "B P2" to r write r close f goback.
end program s2.
''')
case('490', s490q(), IBM, ways='rcJ', exp=ok('A P1\nA P2\nB P1\nB P2\n', files={'o.dat': 'A P1A P2B P1B P2'}))

# ---- 491 T1317 x T1328: IBM class K method BY VALUE A calls TS (by reference ADDRESS OF A) and TV (by value ADDRESS OF A), and M writes with a constant in RECORD CONTAINS
S491 = F('''identification division.
program-id. "M" recursive.
environment division.
configuration section.
repository.
class K is "K".
input-output section.
file-control.
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd f record contains kk.
    01 r pic x(4).
working-storage section.
78 kk value 4.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
01 w8 pic s9(9) binary value 8.
01 flg pic s9(9) binary value 1.
procedure division.
invoke K new returning o
invoke o "m1" using by value v flg
display "V " v
move 2 to flg
invoke o "m1" using by value w8 flg
display "V " v
open output f
move "ABCD" to r write r
move "EFGH" to r write r
close f
open input f
read f next at end display "end" end-read
display r
read f next at end display "end" end-read
display r
close f
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 z pic s9(9) binary value 55.
01 w pic s9(9) binary value 42.
linkage section.
01 a pic s9(9) binary.
01 flg pic s9(9) binary.
procedure division using by value a flg.
display "in " a
if flg = 1
    call "TS" using by reference address of a
    display "TS A " a
else
    call "TV" using by value address of a
    display "TV A " a
end-if
display "Z " z " W " w
goback.
end method "m1".
end object.
end class K.
identification division.
program-id. "TS".
data division.
working-storage section.
01 t1 pic s9(9) binary value 42.
linkage section.
01 p usage pointer.
procedure division using p.
set p to address of t1
goback.
end program "TS".
identification division.
program-id. "TV".
data division.
linkage section.
01 p usage pointer.
01 l pic s9(9) binary.
procedure division using by value p.
set address of l to p
add 1 to l
goback.
end program "TV".
''')
case('491', S491, IBM, ways='r', exp=ok('in 000000007\nTS A 000000042\nZ 000000055 W 000000042\nV 000000007\nin 000000008\nTV A 000000009\nZ 000000055 W 000000042\nV 000000007\nABCD\nEFGH\n', files={'o.dat': 'ABCDEFGH'}))

# ---- 494 T1317 x T1351: IBM RECURSIVE with ALTER and a constant in RECORD CONTAINS KK of "4"
ALTER_MSG = 'not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF'
CONST_MSG = 'the RECORD clause of F needs an integer, and the constant KK has the value "4": write the number'
S494 = F('''identification division.
program-id. R is recursive.
environment division.
input-output section.
file-control.
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd f record contains kk.
    01 rec pic x(4).
working-storage section.
78 kk value "4".
* cobaltite-lint: allow-file FLW002, DAT010
procedure division.
perform j thru px
alter j to proceed to p2
open output f
move "ABCD" to rec
write rec
close f
goback.
j.
go to p1.
p1.
display "P1" go to px.
p2.
display "P2".
px.
exit.
end program R.
''')
case('494', S494, IBM, ways='rcJKkL', exp=bad([ALTER_MSG, CONST_MSG], absent=['o.dat']),
     K=dict(bad([ALTER_MSG, CONST_MSG], code=1), each_by={ALTER_MSG: ['compile', 'java', 'run'], CONST_MSG: ['compile', 'java', 'run']}),
     k=dict(told(no=[ALTER_MSG, CONST_MSG]), code=0), L=ok())

# ---- 495 T1328 x T1351: IBM method with ALTER and D behind B, and the two remedies
ALTER_METHOD_MSG = 'not supported: ALTER in a method, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF'
D_MSG = 'not supported: D, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: use B, or write SET ADDRESS OF D TO ADDRESS OF B before it'
IBM_METHOD_HEAD = '''environment division.
configuration section.
repository.
class K is "K".
data division.
working-storage section.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
procedure division.
invoke K new returning o
invoke o "m1" using by value v
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 z pic s9(9) binary value 55.
01 w pic s9(9) binary value 42.
linkage section.
01 a pic s9(9) binary.
01 b redefines a pic s9(9) binary.
01 d redefines a pic s9(9) binary.
procedure division using by value b.
'''
S495 = F('''identification division.
program-id. "M" recursive.
''' + IBM_METHOD_HEAD.replace('procedure division using by value b.', '* cobaltite-lint: allow-file FLW002, DAT010\nprocedure division using by value b.') + '''j.
go to p1.
p1.
alter j to proceed to p2
display "P1"
if address of d = null
    display "null"
else
    display d
end-if
goback.
p2.
display "P2".
end method "m1".
end object.
end class K.
''')
case('495', S495, IBM, ways='rcJKkL', exp=bad([ALTER_METHOD_MSG, D_MSG], absent=['o.dat']),
     K=dict(bad([ALTER_METHOD_MSG, D_MSG], code=1), each_by={ALTER_METHOD_MSG: ['compile', 'java', 'run'], D_MSG: ['compile', 'java', 'run']}),
     k=dict(told(no=[ALTER_METHOD_MSG, D_MSG]), code=0), L=ok())
# local-storage N must be there, not after linkage: rebuild cleanly
S495_ALTER = F('''identification division.
program-id. "M" recursive.
environment division.
configuration section.
repository.
class K is "K".
data division.
working-storage section.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
procedure division.
invoke K new returning o
invoke o "m1" using by value v
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 n pic 9 value 2.
linkage section.
01 a pic s9(9) binary.
procedure division using by value a.
j.
go to begin-here.
begin-here.
go to p1 p2 depending on n
p1.
display "P1"
goback.
p2.
display "P2".
end method "m1".
end object.
end class K.
''')
case('495-remedy-alter', S495_ALTER, IBM, ways='r', exp=ok('P2\n'))
S495_D = F('''identification division.
program-id. "M" recursive.
environment division.
configuration section.
repository.
class K is "K".
data division.
working-storage section.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
procedure division.
invoke K new returning o
invoke o "m1" using by value v
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 n pic 9 value 1.
linkage section.
01 a pic s9(9) binary.
01 b redefines a pic s9(9) binary.
01 d redefines a pic s9(9) binary.
procedure division using by value b.
j.
go to begin-here.
begin-here.
go to p1 p2 depending on n
p1.
set address of d to address of b
if address of d = null
    display "null"
else
    display d
end-if
goback.
p2.
display "P2".
end method "m1".
end object.
end class K.
''')
case('495-remedy-d', S495_D, IBM, ways='r', exp=ok('000000007\n'))

# ---- 496 T1328 x T1317: the policy levels
A_MSG = 'not supported: A, as it does not have storage of its own, nor is it a parameter; the parameter B has its storage: use B, or write SET ADDRESS OF A TO ADDRESS OF B before it'
UCA_MSG = 'not supported: the address of A, as the parameters B and C have one storage by REDEFINES: no page tells where each of them is then'
JAVA_STORAGE = 'not supported in Java: S has an item after USING beside one with the same storage'
M2112 = 'not supported: B beside A, which has the same storage, after USING of a method, which is only executed for programs'
S496A = F('''identification division.
program-id. M.
data division.
working-storage section.
01 x pic x(4) value "abcd".
01 y pic x(4) value "1234".
procedure division.
call "S" using x y
goback.
end program M.
identification division.
program-id. S.
data division.
working-storage section.
01 w pic x(4) value "WXYZ".
linkage section.
01 a pic x(4).
01 b redefines a pic x(4).
01 c pic x(4).
procedure division using b c.
set address of b to address of c
display "A " a " B " b
goback.
end program S.
''')
case('496a', S496A, IBM, ways='rcJK', exp=bad(A_MSG), K=dict(bad(A_MSG, code=1), each_by={A_MSG: ['compile', 'java', 'run']}))
case('496a-uac', S496A, IBM + ' --unspecified UCA078=unguaranteed', ways='rcJK', exp=bad(A_MSG), K=dict(bad(A_MSG, code=1), each_by={A_MSG: ['compile', 'java', 'run']}))
S496B = F('''identification division.
program-id. M.
data division.
working-storage section.
01 x pic x(4) value "abcd".
01 y pic x(4) value "1234".
procedure division.
call "S" using x x
goback.
end program M.
identification division.
program-id. S.
data division.
working-storage section.
01 q pointer.
01 w pic x(4) value "WXYZ".
linkage section.
01 a pic x(4).
01 b redefines a pic x(4).
01 c redefines a pic x(4).
01 z pic x(4).
procedure division using b c.
set address of a to address of w
set q to address of a
set address of z to q
display z
goback.
end program S.
''')
case('496b', S496B, IBM, ways='rcJK', exp=bad(UCA_MSG), K=dict(bad(UCA_MSG, code=1), each_by={UCA_MSG: ['compile', 'java', 'run']}))
case('496b-uac', S496B, IBM + ' --unspecified UCA078=unguaranteed', ways='rcJK', exp=ok('WXYZ\n', err='UCA078'),
     J=bad([JAVA_STORAGE, 'UCA078']), K=dict(bad(JAVA_STORAGE, code=1), each_by={JAVA_STORAGE: ['java']}))
S496C = F('''identification division.
program-id. "M" recursive.
environment division.
configuration section.
repository.
class K is "K".
data division.
working-storage section.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
procedure division.
invoke K new returning o
invoke o "m1" using by value v
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 w pic s9(9) binary value 42.
linkage section.
01 a pic s9(9) binary.
01 b redefines a pic s9(9) binary.
procedure division using by value a b.
set address of a to address of w
goback.
end method "m1".
end object.
end class K.
''')
case('496c', S496C, IBM, ways='rcJK', exp=bad(M2112), K=dict(bad(M2112, code=1), each_by={M2112: ['compile', 'java', 'run']}))
S496D = F('''identification division.
program-id. m.
environment division.
input-output section.
file-control.
    select k0 assign to "k0.dat".
    select f assign to "o.dat" organization sequential.
data division.
file section.
    fd k0.
    01 w pic x(4).
    78 kk value next.
    fd f record contains kk.
    01 r pic x(4).
working-storage section.
01 n pic 9(4) value 3.
01 st pic xx value "zz".
procedure division.
open output f
move "ABCD" to r
write r
close f
open input f
read f next at end display "end" end-read
display r "."
close f
stop run.
''')
for tag, more in (('', ''), ('-unguaranteed', ' --unspecified UDT047=unguaranteed'), ('-measured', ' --unspecified UDT047=measured')):
    case('496d' + tag, S496D, MF + more, ways='rcJK', exp=bad('UDT047', absent=['o.dat']),
         K=dict(bad('UDT047', code=1), each_by={'UDT047': ['compile', 'java', 'run']}))

# ---- 512 T1317 x T1351 with T1402: at MF:VC-9.0, the constant in RECORD CONTAINS and the recursive ALTER
S1400A = '''       identification division.
       program-id. m.
       environment division.
       input-output section.
       file-control.
       select k0 assign to "k0.dat".
       select f assign to "o.dat" organization sequential.
       data division.
       file section.
       fd k0.
       01 w pic x(4).
       78 k4 value 4.
       78 k2 value 2.
       78 k10 value 10.
       78 k3 value 3.
       fd f record contains k4 characters.
       01 r pic x(4).
       working-storage section.
       01 n pic 9(4) value 3.
       01 st pic xx value "zz".
       procedure division.
       open output f
       move "ABCD" to r
       write r
       move "EFGH" to r
       write r
       close f
       open input f
       move all "z" to r
       read f next at end display "end" end-read
       display r "."
       move all "z" to r
       read f next at end display "end" end-read
       display r "."
       close f
       stop run.
'''
C9 = '--dialect MF:VC-9.0'
case('512-1400a-9', S1400A, C9, ways='rcJ', exp=ok('ABCD.\nEFGH.\n', files={'o.dat': 'ABCDEFGH'}))
S402 = F('''IDENTIFICATION DIVISION.
PROGRAM-ID. M.
PROCEDURE DIVISION.
CALL "R"
STOP RUN.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. R.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 D PIC 9 VALUE 0.
LOCAL-STORAGE SECTION.
01 N PIC 9 VALUE 0.
01 K PIC 9 VALUE 0.
PROCEDURE DIVISION.
S0 SECTION 0.
A1.
ADD 1 TO D MOVE D TO N
PERFORM J THRU PX IF N = 1 OR N > 3 ALTER J TO PROCEED TO P2
ELSE IF N = 2 ALTER J TO PROCEED TO P3 END-IF END-IF
IF N < 3 CALL "R" END-IF
PERFORM J THRU PX
GOBACK.
J.
GO TO P1.
P1.
DISPLAY N " P1" GO TO PX.
P2.
DISPLAY N " P2" GO TO PX.
P3.
DISPLAY N " P3".
PX.
EXIT.
END PROGRAM R.
''')
case('512-ctl-402-9', S402, C9, ways='rcJ', exp=ok('1 P1\n2 P1\n3 P1\n3 P1\n2 P3\n1 P2\n'), assumed='run.program-names', notes='D+')

# ---- 515 T1328: the Told filter on the suffixed refusal (IBM method, D behind the parameter B)
M515 = '''identification division.
program-id. "M" recursive.
environment division.
configuration section.
repository.
class K is "K".
data division.
working-storage section.
01 o usage object reference K.
01 v pic s9(9) binary value 7.
procedure division.
invoke K new returning o
invoke o "m1" using by value v
goback.
end program "M".
identification division.
class-id. K inherits Base.
environment division.
configuration section.
repository.
class Base is "java.lang.Object"
class K is "K".
identification division.
object.
procedure division.
identification division.
method-id. "m1".
data division.
local-storage section.
01 z pic s9(9) binary value 55.
01 w pic s9(9) binary value 42.
INSERT_LOCAL
linkage section.
01 a pic s9(9) binary.
01 b redefines a pic s9(9) binary.
01 d redefines a pic s9(9) binary.
procedure division using by value b.
INSERT_BEFORE
if address of d = null display "null" else display d end-if
goback.
end method "m1".
end object.
end class K.
'''
S515A = F(M515.replace('INSERT_LOCAL', '01 bad pic 9s.').replace('INSERT_BEFORE', 'move 1 to bad\nmove 2 to bad'))
S515B = F(M515.replace('INSERT_LOCAL', '').replace('INSERT_BEFORE', 'move 1 to nope\nmove 2 to nope'))
case('515a', S515A, IBM, ways='rK', exp=bad([D_MSG, 'the length of BAD is not known', 'not supported: BAD'], code=1),
     K=dict(bad('the length of BAD is not known', code=1), each_by={'the length of BAD is not known': ['compile', 'java', 'run']},
            not_told=['the parameter B has its storage'], withheld_min={'run': 1, 'compile': 1, 'java': 1}))
case('515b', S515B, IBM, ways='rK', exp=bad([D_MSG, 'NOPE is not defined'], code=1),
     K=dict(bad('NOPE', code=1), each_by={'NOPE': ['compile', 'java', 'run']},
            not_told=['the parameter B has its storage'], withheld_min={'run': 1, 'compile': 1, 'java': 1}))
