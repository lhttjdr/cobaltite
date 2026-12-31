# The places where the runtime itself reads an item: each program displays BEFORE, uses the item which got the NULL, then AFTER.
src=open('gen.py').read()
exec(src[:src.index('# 001, 002: nothing looks')])
F1='format = 1\n[[sql]]\nstatement = "SELECT D, N FROM T"\nrows = [[{d}, {n}]]'
def sw(id, null, items, body, env='', more='', tail='', files='', fetch=None, sect='', ok=False, shows='', head='@head', post='', who=None):
    top=''
    if more!=3 and more.startswith('TOP:'):
        top,_,more=more[4:].partition('|')
        top='\n'+top
    rows3 = more==3
    if rows3: more=''
    inp=F1.replace('format = 1','format = 1'+top).format(d='{ null = true }' if null=='D' else '"new"', n='{ null = true }' if null=='N' else 5)+more
    if rows3: inp=inp.replace('5]]','5], ["b", 6], ["c", 7]]')
    h=head+'\n' if not env and not files else '$SET SQL\nidentification division.\nprogram-id. M.\n'+(f'environment division.\n{env}' )+'data division.\n'+files+'working-storage section.\n'
    s=h+'@items\n'+items+sect+(fetch or '@fetch\n')+'display "BEFORE"\n'+body+('\nstop run.' if not post else post)
    case(id,id,s+('\n'+tail if tail else ''),inp,'BEFORE'+('\n'+shows if shows else ''),None if ok else told(who or null))
IO='input-output section.\nfile-control.\n'
A='display "AFTER".'
# 1 exit status
sw('x-goback-ret','N','','goback returning N.',post=' ')
sw('x-goback-giv','N','','goback giving N.',post=' ')
sw('x-stop-giv','N','','stop run giving N.',post=' ')
sw('x-stop-ret','N','','stop run returning N.',post=' ')
sw('x-exit-giv','N','','exit program giving N\ndisplay "GOES ON".',ok=True,shows='GOES ON')
sw('x-rc-move','N','','move N to RETURN-CODE '+A)
SUBN='end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nlinkage section.\n01 PN pic s9(9) comp-5.\nprocedure division using PN.\n'
S2='''end program M.
identification division.
program-id. SUB.
data division.
working-storage section.
@items
linkage section.
01 PN pic s9(9) comp-5.
procedure division using PN.
exec sql declare C1 cursor for select D, N from T end-exec
exec sql open C1 end-exec
exec sql fetch C1 into :D, :%s end-exec
'''
nof='procedure division.\n'
sw('x-rc-ref-first','N','','call "SUB" using RETURN-CODE '+A+'\ngoback.',post=' ',head='@head-32',fetch=nof,tail=S2%'PN'+'goback.\nend program SUB.',shows='AFTER',ok=True)
sw('x-rc-ref-stop','N','','call "SUB" using RETURN-CODE '+A+'\nstop run.',post=' ',head='@head-32',fetch=nof,tail=S2%'PN'+'goback.\nend program SUB.',shows='AFTER',ok=True)
# called programs
cal=lambda g: S2%'N'+g+'\nend program SUB.'

sw('c-ret-item','N','01 N2 pic s9(9) comp-5 value 1.\n','call "SUB" using N2 returning N2\nmove N2 to E display "N2 " E.',fetch=nof,tail=cal('goback returning N.'))
sw('c-ret-rc','N','01 N2 pic s9(9) comp-5 value 1.\n','call "SUB" using N2\nmove RETURN-CODE to E display "RC " E.',fetch=nof,tail=cal('goback returning N.'))
sw('c-ret-unused','N','01 N2 pic s9(9) comp-5 value 1.\n','call "SUB" using N2 display "BACK"\nmove 0 to RETURN-CODE.',fetch=nof,tail=cal('goback returning N.'))
sw('c-exit','N','01 N2 pic s9(9) comp-5 value 1.\n','call "SUB" using N2 display "BACK".',fetch=nof,tail=cal('exit program returning N.'))
sw('c-stop','N','01 N2 pic s9(9) comp-5 value 1.\n','call "SUB" using N2 display "BACK".',fetch=nof,tail=cal('stop run giving N.'))
MID='end program M.\nidentification division.\nprogram-id. MID.\nprocedure division.\ncall "SUB" using RETURN-CODE display "IN MID"\ngoback.\n'
sub3=(S2%'PN'+'goback.\nend program SUB.').replace('end program M.','end program MID.')
sw('c-rc-ref','N','','call "MID" display "BACK"\nmove RETURN-CODE to E display "RC " E.',head='@head-32',fetch=nof,tail=MID+sub3,shows='IN MID\nBACK\nRC 0',ok=True)
sw('c-rc-ref-unused','N','','call "MID" display "BACK"\nmove 0 to RETURN-CODE.',head='@head-32',fetch=nof,tail=MID+sub3,shows='IN MID\nBACK',ok=True)
sw('c-rc-ref-giving','N','01 N2 pic s9(9) comp-5 value 1.\n','call "MID" returning N2 display "BACK"\nmove N2 to E display "N2 " E.',head='@head-32',fetch=nof,tail=MID+sub3,shows='IN MID\nBACK\nN2 0',ok=True)
# 3 special registers
sw('s-sortret','N','','move N to SORT-RETURN '+A)
# 4 file status and keys
rel=IO+'select F assign to "f.dat" organization relative access dynamic relative key N file status FS.\n'
fd='file section.\nfd F.\n01 R pic x(5).\n'
ff='\n[files]\n"f.dat" = "f.dat"'
sw('f-status-own','D','','open output F display "FS " D(1:2) close F.',env=IO+'select F assign to "f.dat" organization line sequential file status D2.\n',files=fd,more=ff,ok=True,shows='FS 00') if 0 else None
sw('f-relkey-write','N','01 FS pic xx value "zz".\n','open i-o F move "r" to R write R display "FS " FS close F.',env=rel.replace('select F','select optional F'),files=fd,more=ff)
sw('f-relkey-read','N','01 FS pic xx value "zz".\n','open i-o F read F invalid key display "NO" end-read display "FS " FS close F.',env=rel.replace('select F','select optional F'),files=fd,more=ff)
sw('f-relkey-start','N','01 FS pic xx value "zz".\n','open i-o F start F key = N invalid key display "NO" end-start display "FS " FS close F.',env=rel.replace('select F','select optional F'),files=fd,more=ff)
sw('f-relkey-seq','N','01 FS pic xx value "zz".\n','open i-o F read F next at end display "END" end-read display "FS " FS close F.',env=rel.replace('select F','select optional F'),files=fd,more=ff,ok=True,shows='END\nFS 10')
idx=IO+'select optional F assign to "f.dat" organization indexed access dynamic record key K file status FS.\n'
fdi='file section.\nfd F.\n01 R.\n  05 K pic x(5).\n  05 V pic x(3).\n'
fk='procedure division.\nopen i-o F\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :K, :N end-exec\n'
for w,b in (('write','move "v" to V write R'),('read','read F invalid key display "NO" end-read'),('delete','delete F invalid key display "NO" end-delete'),('start','start F key >= K invalid key display "NO" end-start')):
    sw('f-idxkey-'+w,'D','01 FS pic xx value "zz".\n',b+' display "FS " FS close F.',env=idx,files=fdi,more=ff,fetch=fk,who='R' if w=='write' else 'F')
# 5 lengths
var=IO+'select F assign to "f.dat" organization sequential.\n'
sw('l-varying','N','','open output F move "abc" to R write R '+A[:-1]+' close F.',env=var,files='file section.\nfd F record varying from 1 to 5 depending on N.\n01 R pic x(5).\n',more=ff)
sw('l-odo-write','N','','open output F move "abc" to R write R from T1 '+A[:-1]+' close F.',env=var,files=fd,more=ff,sect='01 T1.\n  05 E1 pic x occurs 1 to 7 depending on N value "t".\n')
sw('l-odo-record','N','','open output F write R '+A[:-1]+' close F.',env=var,files='file section.\nfd F.\n01 R.\n  05 E1 pic x occurs 1 to 7 depending on N.\n',more=ff)
sw('l-advancing','N','','open output F move "abc" to R write R after advancing N lines '+A[:-1]+' close F.',env=var,files=fd,more=ff)
sw('l-linage','N','','open output F move "abc" to R write R '+A[:-1]+' close F.',env=var,files='file section.\nfd F linage is N lines.\n01 R pic x(5).\n',more=ff)
# 6 ASSIGN
sw('a-assign','D','','open output F '+A[:-1]+' close F.',env=IO+'select F assign to dynamic D organization line sequential.\n',files=fd,more='\n[files]\n"new" = "f.dat"\n"old" = "f.dat"')
# 7 CALL by an item
sw('n-call','D','','call D on exception display "NO" end-call '+A)
sw('n-cancel','D','','cancel D '+A)
# 8 SQL
ot='\n[[sql]]\nstatement = "INSERT INTO T ..."\nsqlcode = 0'
sw('q-insert','N','','exec sql insert into T values (:N) end-exec '+A,more=ot)
sw('q-open','D','','exec sql open C2 end-exec '+A,fetch='procedure division.\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql declare C2 cursor for select V from T where V = :D end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D, :N end-exec\n',more='\n[[sql]]\nstatement = "SELECT V ..."\nrows = []')
sw('q-prepare','D','','exec sql prepare S1 from :D end-exec '+A,more='\nother') if 0 else None
sw('q-prepare','D','','exec sql prepare S1 from :D end-exec '+A,more='TOP:other-sql = {{ sqlcode = 0 }}|')
sw('q-immediate','D','','exec sql execute immediate :D end-exec '+A,more=ot)
sw('q-connect','D','','exec sql connect to :D end-exec '+A,more='\n[[sql]]\nstatement = "CONNECT ..."\nsqlcode = 0')
sw('q-using','D','01 Q pic x(30) value "INSERT INTO T VALUES (?)".\n','exec sql prepare S1 from :Q end-exec exec sql execute S1 using :D end-exec '+A,more='TOP:other-sql = {{ sqlcode = 0 }}|')
sw('q-indicator','N','01 J pic s9(4) comp-5 value -1.\n','exec sql insert into T values (:N:J) end-exec '+A,more=ot,ok=True,shows='AFTER')
# 9 the screen
sw('t-display-at','D','','display D line 3 column 1 '+A,more='TOP:keys = [\"{{Enter}}\"]|')
sw('t-line','N','','display "x" line N column 1 '+A,more='TOP:keys = [\"{{Enter}}\"]|')
sw('t-accept','D','','accept D line 3 column 1 '+A,more='TOP:keys = [\"{{Enter}}\"]|')
sw('t-section','D','','display S1 '+A,sect='screen section.\n01 S1.\n  02 line 2 column 1 pic x(5) from D.\n',more='TOP:keys = [\"{{Enter}}\"]|',who='(screen)')
k="more='TOP:keys = [\"{{Enter}}\", \"{{Enter}}\"]|'"
KEY='TOP:keys = ["{{Enter}}", "{{Enter}}"]|'
sw('t-column','N','','display "x" line 2 column N '+A,more=KEY)
sw('t-at','N','01 X1.\n  05 N4 pic 9(4) value 0303.\n','display "x" at N4 '+A,more=KEY,who='N4',fetch='procedure division.\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D, :N4 end-exec\n')
sw('t-size','N','','display "xyz" line 2 column 1 size N '+A,more=KEY)
sw('t-colour','N','','display "x" line 2 column 1 with foreground-color N '+A,more=KEY)
sw('t-accept-line','N','01 X1 pic x(3) value "q".\n','accept X1 line N column 1 '+A,more=KEY)
sw('t-accept-timeout','N','01 X1 pic x(3) value "q".\n','accept X1 line 2 column 1 time-out after N '+A,more=KEY)
TT='01 TT.\n  05 E1 pic x(3) occurs 9 value "t".\n'
sw('t-subscript','N',TT,'display E1(N) line 2 column 1 '+A,more=KEY)
sw('t-accept-subscript','N',TT,'accept E1(N) line 2 column 1 '+A,more=KEY)
sw('t-section-line','N','','display S1 '+A,sect='screen section.\n01 S1.\n  02 line N column 1 value "x".\n',more=KEY)
sw('t-section-colour','N','','display S1 '+A,sect='screen section.\n01 S1.\n  02 line 2 column 1 foreground-color N value "x".\n',more=KEY)
sw('t-section-to','N',TT,'accept S1 '+A,sect='screen section.\n01 S1.\n  02 line 2 column 1 pic x(3) to E1(N).\n',more='TOP:keys = ["a{{Enter}}"]|',shows='--- screen for ACCEPT 1, cursor at 2,1 ---\n---')
sw('t-section-to-untouched','N',TT,'accept S1 '+A,sect='screen section.\n01 S1.\n  02 line 2 column 1 pic x(3) to E1(N).\n',more=KEY,ok=True,shows='--- screen for ACCEPT 1, cursor at 2,1 ---\n---\n--- screen at the end, cursor at 3,1 ---\nAFTER\n---')
sw('t-section-using','D','','display S1 '+A,sect='screen section.\n01 S1.\n  02 line 2 column 1 pic x(5) using D.\n',more=KEY,who='(screen)')
OD='01 GO.\n  05 E3 pic x(2) occurs 1 to 7 depending on N value "t".\n'
sw('m-json-into','N',TT+'01 GJ.\n  05 F1 pic x(3) value "f1".\n','json generate E1(N) from GJ '+A)
sw('m-json-parse','D','01 GJ.\n  05 F1 pic x(3) value "f1".\n','json parse D into GJ '+A)
sw('m-xml-parse','D','','xml parse D processing procedure XP '+A,post='\nstop run.\nXP. continue.')
# RETURN-CODE keeps the NULL only where the CALL has RETURNING
s2r=S2%'PN'+'goback.\nend program SUB.'
MIR=MID.replace('using RETURN-CODE','using RETURN-CODE returning N2').replace('procedure division.','data division.\nworking-storage section.\n01 N2 pic s9(9) comp-5 value 1.\nprocedure division.')
N2='01 N2 pic s9(9) comp-5 value 1.\n'
sw('y-first','N',N2,'call "SUB" using RETURN-CODE returning N2 '+A+'\ngoback.',post=' ',head='@head-32',fetch=nof,tail=s2r,shows='AFTER',who='RETURN-CODE')
sw('y-stop','N',N2,'call "SUB" using RETURN-CODE returning N2 '+A+'\nstop run.',post=' ',head='@head-32',fetch=nof,tail=s2r,shows='AFTER',who='RETURN-CODE')
sw('y-looked','N',N2,'call "SUB" using RETURN-CODE returning N2 '+A+'\nmove RETURN-CODE to E.',head='@head-32',fetch=nof,tail=s2r,shows='AFTER',who='RETURN-CODE')
sw('y-called','N','','call "MID" display "BACK"\nmove RETURN-CODE to E display "RC " E.',head='@head-32',fetch=nof,tail=MIR+sub3,shows='IN MID',who='RETURN-CODE')
sw('y-given-first','N',N2,'call "SUB" using RETURN-CODE returning N2 '+A+'\nmove 0 to RETURN-CODE goback.',post=' ',head='@head-32',fetch=nof,tail=s2r,shows='AFTER',ok=True)
# 10 SORT
srt='01 T1.\n  05 E1 pic x(5) occurs 3 value "t".\n'
fe='procedure division.\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :E1, :N1 end-exec\n'
sw('o-table','D',srt+'01 N1T.\n  05 N1 pic s9(9) comp-5 occurs 3.\n','sort E1 on ascending key E1 '+A,fetch=fe,who='E1',more=3)
sd=IO+'select S assign to "s.tmp".\n'
sw('o-release','D','','sort S on ascending key SR input procedure INP output procedure OUTP '+A,env=sd,files='file section.\nsd S.\n01 SR pic x(5).\n',post='\nstop run.\nINP. release SR from D display "RELEASED".\nOUTP. return S at end display "END" end-return.',who='SR')
sw('o-varying','D','','move "abcde" to D sort S on ascending key SR input procedure INP output procedure OUTP '+A,env=sd,files='file section.\nsd S.\n01 SR pic x(5).\n',post='\nstop run.\nINP. release SR from D.\nOUTP. return S at end display "END" end-return display "SR " SR.',ok=True,shows='SR abcde\nAFTER')
# 11 P11
sw('p-unstring','D','01 X1 pic x(5) value "q".\n01 X2 pic x(5) value "q".\n','unstring D delimited by "," into X1 X2 '+A)
sw('p-level88','D','','if IS-OLD display "OLD" end-if '+A,fetch=None,sect='01 G8.\n  05 D8 pic x(5) value "old".\n    88 IS-OLD value "old".\n') if 0 else None
sw('p-level88','D','01 G8.\n  05 D8 pic x(5) value "old".\n    88 IS-OLD value "old".\n','if IS-OLD display "OLD" end-if '+A,fetch='procedure division.\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D8, :N end-exec\n',who='IS-OLD')
sw('p-address','D','','set address of L1 to address of D display "SET"\ndisplay L1.',sect='linkage section.\n01 L1 pic x(5).\n',shows='SET',who='L1')
sw('p-odo','N','','display T1.',sect='01 T1.\n  05 E1 pic x occurs 1 to 7 depending on N value "t".\n')
sw('p-goto','N','','go to P1 P2 depending on N.\nP1. display "P1".\nP2. display "P2".')
sw('p-edited','N','','move N to E display "MOVED".')
sw('p-edited-text','D','01 X1 pic xxbxxx value "q".\n','move D to X1 display "MOVED".')
sw('p-justified','D','01 X1 pic x(9) justified right value "q".\n','move D to X1 display "MOVED".')
sw('p-corr','D','01 G1.\n  05 F1 pic x(5) value "f1".\n  05 F2 pic x(3) value "f2".\n01 G2.\n  05 F1 pic x(5) value "g1".\n  05 F2 pic x(3) value "g2".\n','move corresponding G1 to G2 display "F2 " F2 of G2\ndisplay F1 of G2.',fetch='procedure division.\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :G1.F1, :N end-exec\n',shows='F2 f2',who='F1')
# 12 others
sw('r-upon-env','D','','display D upon environment-name '+A)
sw('r-upon-arg','N','','display N upon argument-number '+A)
sw('r-argval','D','','display D upon command-line '+A)
sw('r-pointer','N','01 X1 pic x(9) value "q".\n','string "a" delimited by size into X1 with pointer N '+A)
sw('r-search','N','01 T1.\n  05 E1 pic x occurs 9 indexed by I1 value "t".\n','set I1 to N '+A)
sw('r-varying','N','','perform varying E2 from N by 1 until E2 > 9 display "R" end-perform '+A,sect='01 E2 pic s9(4) comp-5 value 1.\n')
sw('r-initialize','D','01 G1.\n  05 F1 pic x(5) value "f1".\n','initialize G1 replacing alphanumeric data by D display "MOVED"\ndisplay F1.',shows='MOVED',who='F1')
sw('r-sleep','N','','call "CBL_THREAD_SLEEP" using by value N '+A)
sw('r-write-file','D','01 H pic x(4) comp-5.\n','call "CBL_CREATE_DIR" using D '+A)
sw('r-toupper','D','','call "CBL_TOUPPER" using D by value 5 size 4 '+A)
sw('r-allocate','N','01 PT pointer.\n','allocate N characters returning PT '+A)
sw('r-xml','D','01 X1 pic x(80).\n01 G1.\n  05 F1 pic x(5) value "f1".\n','xml generate X1 from G1 '+A,fetch='procedure division.\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :F1, :N end-exec\n',who='F1')
sw('r-json','D','01 X1 pic x(80).\n01 G1.\n  05 F1 pic x(5) value "f1".\n','json generate X1 from G1 '+A,fetch='procedure division.\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :F1, :N end-exec\n',who='F1')
P = P.replace('@@ sqlca', '@@ head-32\n$SET SQL NOP64\nidentification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n@@ sqlca')
P = P.replace('@@ fetch\n', '@@ items\n' + P.split('@@ sqlca\n')[1].split('@@')[0] + P.split('@@ items-only\n')[1].split('@@')[0] + '@@ fetch\n', 1)
# 13 what is read later than at its statement, or by other names
sw('z-linage-page','N','','display "NEXT" write R after advancing page '+A[:-1]+' close F.',env=var,files='file section.\nfd F linage is N lines.\n01 R pic x(5).\n',more=ff,fetch='procedure division.\nopen output F move "abc" to R write R\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D, :N end-exec\n',shows='NEXT')
sw('z-start-size','N','01 FS pic xx value "zz".\n','move "k" to K start F key >= K with size N invalid key display "NO" end-start display "FS " FS close F.',env=idx,files=fdi,more=ff,fetch='procedure division.\nopen i-o F\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D, :N end-exec\n')
RP='file section.\nfd F report is RPT.\nreport section.\nrd RPT%s page limit is 20 lines first detail 2 last detail 15.\n%s'
sw('z-report-source','D','','open output F initiate RPT generate L1 display "GENERATED" terminate RPT close F.',env=var,files=RP%('','01 L1 type detail line plus 1.\n  05 column 1 pic x(5) source D.\n'),more=ff,who='(line of a report)')
sw('z-report-control','D','','open output F initiate RPT generate L1 display "GENERATED" terminate RPT close F.',env=var,files=RP%(' control is D','01 L1 type detail line plus 1.\n  05 column 1 pic x(5) value "x".\n01 type control footing D line plus 1.\n  05 column 1 pic x(5) value "f".\n'),more=ff,ok=True,shows='GENERATED')
RC=RP%(' control is D','01 L1 type detail line plus 1.\n  05 column 1 pic x(5) value "x".\n01 type control footing D line plus 1.\n  05 column 1 pic x(5) value "f".\n')
sw('z-report-control-2','D','','open output F initiate RPT generate L1 display "ONE" generate L1 display "TWO" terminate RPT close F.',env=var,files=RC,more=ff,shows='ONE')
sw('z-report-control-later','D','','generate L1 display "TWO" terminate RPT close F.',env=var,files=RC,more=ff,fetch='procedure division.\nopen output F initiate RPT generate L1\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D, :N end-exec\n')
sw('z-report-sum','N','','open output F initiate RPT generate L1 display "GENERATED" terminate RPT close F.',env=var,files=RP%(' control is final','01 L1 type detail line plus 1.\n  05 column 1 pic 9(5) source N.\n01 type control footing final line plus 1.\n  05 column 1 pic 9(5) sum N.\n'),more=ff)
sw('z-exhibit','D','','exhibit named D '+A)
sw('z-search-all','N','01 T1.\n  05 E1 pic 9(3) occurs 9 ascending key E1 indexed by I1 value 1.\n','search all E1 at end display "NONE" when E1(I1) = N display "FOUND" end-search '+A)
sw('z-described','D','','call "EXT" using D '+A,more='\n[[calls]]\nprogram = "EXT"\nreturn-code = 0')
sw('z-q-at','D','','exec sql at :D insert into T values (1) end-exec '+A,more=ot)
sw('z-q-for','N','01 TT.\n  05 E1 pic x(3) occurs 9 value "t".\n','exec sql for :N insert into T values (:E1) end-exec '+A,more=ot)
sw('z-q-absolute','N','','exec sql fetch absolute :N C1 into :D end-exec '+A,fetch='procedure division.\nexec sql declare C1 scroll cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D, :N end-exec\n')
sw('z-q-disconnect','D','','exec sql disconnect :D end-exec '+A,more='\n[[sql]]\nstatement = "DISCONNECT ..."\nsqlcode = 0')
sub4='end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nworking-storage section.\n@items\nlinkage section.\n01 PR pic s9(9) comp-5.\nprocedure division returning PR.\nexec sql declare C1 cursor for select D, N from T end-exec\nexec sql open C1 end-exec\nexec sql fetch C1 into :D, :PR end-exec\ngoback.\nend program SUB.'
sw('z-header-returning','N','01 N2 pic s9(9) comp-5 value 1.\n','call "SUB" returning N2 display "BACK"\nmove N2 to E display "N2 " E.',fetch=nof,tail=sub4,shows='BACK',who='N2')
# Pro*COBOL with UNSAFE_NULL=YES: fixed format, the SQLCA of the precompiler
WO="a NULL, which Pro*COBOL leaves as it is with UNSAFE_NULL=YES (Pro*COBOL Programmer's Guide 10.2, 5-4)"
def fx(t): return '\n'.join('       '+l if l.split(' ')[0].rstrip('.') in ('identification','program-id','data','working-storage','linkage','01','procedure','end') else '           '+l for l in t.strip().split('\n'))
def ora(id, body, shows, who, tail='', fetch=True):
    head='identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n%s01 N pic s9(9) comp-5 value 7.\n01 N2 pic s9(9) comp-5 value 1.\n01 E pic -(8)9.\nprocedure division.\n'
    get='exec sql select N into :N from T end-exec\n'
    src=head%('exec sql include sqlca end-exec.\n')+(get if fetch else '')+'display "BEFORE"\n'+body
    t=fx(src)+('\n'+fx(tail) if tail else '')
    out.append(f"=== {id} {id} (Pro*COBOL Programmer's Guide 10.2, 5-4)\n--- status {1 if who else 0} dialect MF format FIXED sql oracle preprocess yes precompiler UNSAFE_NULL=YES compiled yes java yes\n{t}\n--- input\nformat = 1\n[[sql]]\nstatement = \"SELECT N ...\"\nrows = [[{{ null = true }}]]\n--- out\nBEFORE"+('\n'+shows if shows else '')+(f'\n--- told\n{who} is used, but what is in it is not known, as it comes from {WO}' if who else ''))
SO='end program M.\nidentification division.\nprogram-id. SUB.\ndata division.\nworking-storage section.\nexec sql include sqlca end-exec.\n01 N pic s9(9) comp-5 value 7.\nprocedure division.\nexec sql select N into :N from T end-exec\n%s\nend program SUB.'
ora('u-goback-ret','goback returning N.','','N')
ora('u-goback-giv','goback giving N.','','N')
ora('u-stop-giv','stop run giving N.','','N')
ora('u-given-first','move 0 to N goback returning N.','',None)
ora('u-called','call "SUB" returning N2\nmove N2 to E display "N2 " E\nmove 0 to return-code stop run.','','N',SO%'goback returning N.',False)
ora('u-called-code','call "SUB"\nmove return-code to E display "RC " E\nstop run.','','N',SO%'goback returning N.',False)
ora('u-called-stop','call "SUB"\ndisplay "BACK"\nstop run.','','N',SO%'stop run giving N.',False)
SI='end program M.\nidentification division.\nprogram-id. MID.\nprocedure division.\ncall "SUB" using return-code display "IN MID"\ngoback.\nend program MID.\nidentification division.\nprogram-id. SUB.\ndata division.\nworking-storage section.\nexec sql include sqlca end-exec.\nlinkage section.\n01 PN pic s9(4) comp.\nprocedure division using PN.\nexec sql select N into :PN from T end-exec\ngoback.\nend program SUB.'
ora('i-rc-called','call "MID" display "BACK"\nmove return-code to E display "RC " E\nstop run.','IN MID\nBACK\nRC 0',None,SI,False)
ora('i-rc-first','call "SUB" using return-code display "BACK"\ngoback.','BACK',None,SI,False)
ora('i-select','goback.','',None)
for k in range(len(out)):
    if out[k].startswith('=== i-'): out[k]=out[k].replace('dialect MF','dialect IBM')
sw('x-given-first','N','','move 0 to N goback returning N.',ok=True,post=' ')
dump=[c for c in out if c.startswith('=== t-section-to')]; out=[c for c in out if c not in dump]
open('dump_cases.txt','w').write(P+'\n'.join(dump)+'\n')
open('sweep_cases.txt','w').write(P+'\n'.join(out)+'\n'); print(len(out),len(dump))
