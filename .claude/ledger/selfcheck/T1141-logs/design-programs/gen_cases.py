import re,sys,csv
W='/home/demo/Workspaces/koopa-rs-t1141-dli-bytes/'
rows={l.split('\t')[0]:l.rstrip('\n').split('\t') for l in open(W+'design/cases/dli.tsv').read().split('\n')[1:] if l}
HEAD=open('/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1141-logs/design-programs/in.toml').read().split('[[ims.status]]')[0]
MSG='''[[ims.messages]]
terminal = "LTERM1"
text = "HELLO"
[[ims.messages]]
terminal = "LTERM2"
text = "AGAIN"
'''
MSG2=MSG.replace('text = "HELLO"\n','text = "HELLO"\nmod = "MODA"\nuser = "USER1"\ngroup = "GROUP1"\n').replace('text = "AGAIN"\n','text = "AGAIN"\nmod = "MODB"\nuser = "USER2"\ngroup = "GROUP2"\n')
AO='[[ims.status]]\ncall = "GU SHOP CUST"\nstatus = "AO"\n'
ITEMS='''01 FN PIC X(4). 01 MSG PIC X(40) VALUE SPACES. 01 E9 PIC 9(9). 01 OK-SEG. 05 FILLER PIC X(4) VALUE X'00090000'. 05 FILLER PIC X(5) VALUE 'FIRST'.
01 N4 PIC S9(9) COMP VALUE 3. 01 B14 PIC X(14) VALUE SPACES. 01 ID8 PIC X(8) VALUE 'CHKP0001'. 01 NM PIC X(8) VALUE 'CBLTDLI'.
01 U-CUST PIC X(9) VALUE 'CUST'. 01 U-ORDER PIC X(9) VALUE 'ORDER'. 01 U-NOTE PIC X(9) VALUE 'NOTE'. 01 U-SUB PIC X(9) VALUE 'SUB'.
01 D-CUST PIC X(11) VALUE 'CUST    *D'. 01 N-CUST PIC X(11) VALUE 'CUST    *N'. 01 N-NOTE PIC X(11) VALUE 'NOTE    *N'. 01 D-NOTE PIC X(11) VALUE 'NOTE    *D'.
01 Q-CUST PIC X(23) VALUE 'CUST    (CUSTNO  = 001)'.
'''
PCBS='01 IOPCB PIC X(64). 01 ALTPCB PIC X(12). 01 MODPCB PIC X(12). 01 DBPCB PIC X(41).\n'
LAST="DISPLAY 'IO=' IOPCB(11:2) ' ALT=' ALTPCB(11:2) ' MOD=' MODPCB(11:2) ' DB=' DBPCB(11:2) '|'.\nGOBACK.\n"
READ='''IDENTIFICATION DIVISION. PROGRAM-ID. M. ENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F1 ASSIGN TO F1.
DATA DIVISION. FILE SECTION. FD F1 RECORDING MODE V RECORD VARYING FROM 1 TO %(size)s DEPENDING L. 01 A PIC X(%(size)s). %(red)s
WORKING-STORAGE SECTION. 01 L PIC 9(4) COMP.
'''+ITEMS+'''LINKAGE SECTION.
'''+PCBS+'''PROCEDURE DIVISION USING IOPCB ALTPCB MODPCB DBPCB.
OPEN OUTPUT F1 MOVE %(n)s TO L MOVE %(text)s TO A(1:%(n)s) WRITE A CLOSE F1 OPEN INPUT F1 READ F1.
'''
MEMORY='''IDENTIFICATION DIVISION. PROGRAM-ID. M. DATA DIVISION.
WORKING-STORAGE SECTION. 01 P POINTER. 01 ST PIC X(4) COMP-5.
'''+ITEMS+'''LINKAGE SECTION. 01 A PIC X(%(size)s). %(red)s
'''+PCBS+'''PROCEDURE DIVISION USING IOPCB ALTPCB MODPCB DBPCB.
CALL "CBL_ALLOC_MEM" USING P BY VALUE %(size)s 0 RETURNING ST SET ADDRESS OF A TO P.
'''
def st(io='  ',alt='  ',mod='  ',db='  '): return f'IO={io} ALT={alt} MOD={mod} DB={db}|'
S=st()
WHY={'read':' is used, but READ left it undefined, as the record of F1 was shorter','memory':' is used, but what is in it is not known, as it comes from memory of CBL_ALLOC_MEM'}
ALL=[]
def c(row,kinds,what,parts,body,out,used=None,told=None,at='CALL',size=40,red='',tail='',msg=0,extra='',db=None,sfx='',accept=None,by='CBLTDLI',java=None,special=None,inp=None):
    """parts: (from, text, length) which are known. used: the item which the run stops at; told: other words. at: the last statement which begins so."""
    id_=f'DLI-{row:03}'; r=rows[id_]
    for k in {'both':('read','memory'),'read':('read',),'memory':('memory',)}[kinds]:
        if isinstance(parts,tuple): parts=[parts]
        if special: src=special; dialect='MF' if k=='memory' else 'IBM'
        else:
            f,t,n=parts[0] if parts else (1,None,0); assert f==1
            q=dict(size=size,red=red,n=n,text=t)
            src=((READ if k=='read' else MEMORY)%q)
            if k=='memory' and n: src+=f'MOVE {t} TO A(1:{n}).\n'
            src+=''.join(f'MOVE {t2} TO A({f2}:{n2}).\n' for f2,t2,n2 in parts[1:])
            src+=body.rstrip('\n')+'\n'+LAST+tail
            dialect='IBM' if k=='read' else 'MF'
        words=told
        if used or told:
            limit=src.index("DISPLAY 'IO=") if at in ('CALL','DISPLAY') and not special and not tail else len(src)
            i=src.rindex(at,0,limit); line=src.count('\n',0,i)+1; col=i-src.rfind('\n',0,i)
            words=f'm.cbl:{line}:{col}: '+(used+WHY[k] if used else told)
        toml=inp if inp is not None else (db(HEAD) if db else HEAD)+({0:'',1:MSG,2:MSG2}[msg])+extra
        stops=bool(used or told) and not accept
        if accept: words=told
        head=f"--- status {'stops' if stops else '0'} dialect {dialect} compiled yes java {'no' if java=='no' else 'refused'}"+(f' accept {accept}' if accept else '')
        t=f"=== dli-{row:03}-{k}{'-'+sfx if sfx else ''} {what} ({r[3]})\n{head}\n{src}--- input\n{toml}--- out\n"+(out+'\n' if out else '')
        if words: t+=f'--- told\n{words}\n'
        words=java or ("not supported in Java: passing on" if k=='memory' and re.search("CALL ('CBLTDLI'|'cbltdli'|NM) ",src) else f'not supported in Java: CALL of {by}, which is not among the given programs')
        if java!='no': t+=f'--- java\n{words}\n'
        ALL.append((id_,k,sfx,stops,t))
def call(fn,*a,by='CBLTDLI'): return f"MOVE '{fn}' TO FN CALL '{by}' USING FN "+' '.join(a)+'.\n'
GU=call('GU','IOPCB','MSG'); GHU=call('GHU','DBPCB','MSG','U-CUST'); ROOT=call('GU','DBPCB','MSG','U-CUST')
H=lambda s: s.encode().hex().upper()
X1=(1,"'X'",1)
M6='DISPLAY MSG(1:6).\n'
OTHER=lambda text: 'DL/I message to '+text
# the count, the function
AN='01 AN REDEFINES A PIC S9(9) COMP.'
CO="MOVE 'GU' TO FN.\nCALL 'CBLTDLI' USING AN FN DBPCB MSG.\n"+M6
c(1,'both','the count in 4 known bytes',(1,"X'00000003'",4),CO,'001AAA\n'+S,red=AN)
c(2,'both','the count with 3 known bytes',(1,"X'00000003'",3),CO,'',used='AN',red=AN)
FN="CALL 'CBLTDLI' USING A IOPCB.\n"
c(3,'both','the function in 4 known bytes',(1,"'SYNC'",4),FN,'DL/I SYNC\n'+S)
c(4,'both','the function with 3 known bytes',(1,"'SYNC'",3),FN,'',used='A')
# what a PCB gets
MV='MOVE A(5:4) TO DBPCB(17:4).\n'
c(5,'memory','unknown bytes in the reserved field of the DB PCB, which DL/I does not write',X1,MV+ROOT+'DISPLAY DBPCB(21:4) DBPCB(37:3).','CUST001\n'+S)
c(6,'memory','a look at that field after the CALL',X1,MV+ROOT+"DISPLAY 'DONE'.\nDISPLAY DBPCB(17:4).",'DONE',used='DBPCB',at='DISPLAY')
c(7,'memory','a look at that field after EXEC DLI',X1,MV+"EXEC DLI GU USING PCB(4) SEGMENT(CUST) INTO(MSG) END-EXEC.\nDISPLAY DBPCB(21:4).\nDISPLAY DBPCB(17:4).",'CUST',used='DBPCB',at='DISPLAY',java='not supported in Java: EXEC DLI')
FI="DISPLAY IOPCB(1:8) IOPCB(11:2) IOPCB(25:24) '|'.\nIF IOPCB(13:4) = X'0124366F' AND IOPCB(17:4) = X'0830052F' AND IOPCB(21:4) = X'0000000%d' AND IOPCB(49:4) = X'2024366F' AND IOPCB(53:6) = X'083005250000' DISPLAY 'TIMES'.\n"
F1='LTERM1    MODA    USER1   GROUP1  |\nTIMES'; F2='LTERM2    MODB    USER2   GROUP2  |\nTIMES'
UN='MOVE A TO IOPCB.\n'; LOOK='DISPLAY IOPCB(9:2).'
c(8,'memory','GU into the I/O PCB, all of which is unknown: the fields it sets',[],UN+GU+FI%1,F1+'\n'+S,size=64,msg=2)
c(8,'memory','bytes 9-10 of that PCB, which GU does not set',[],UN+GU+FI%1+LOOK,F1,used='IOPCB',at='DISPLAY',size=64,msg=2,sfx='reserved')
CK=GU+UN+call('CHKP','IOPCB','MSG')+FI%2
c(9,'memory','CHKP gives the next message into that PCB',[],CK,F2+'\n'+S,size=64,msg=2)
c(9,'memory','bytes 9-10 of that PCB after CHKP',[],CK+LOOK,F2,used='IOPCB',at='DISPLAY',size=64,msg=2,sfx='reserved')
# AIB
R='01 AR REDEFINES A. 05 PIC X(48). 05 AUSE PIC S9(9) COMP. 05 PIC X(12). 05 ARET PIC S9(9) COMP. 05 AREAS PIC S9(9) COMP. 05 PIC X(4). 05 AADR PIC X(4). 05 PIC X(48).'
def sh(*n): return ''.join(f"MOVE {x} TO E9 DISPLAY '{x}=' E9.\n" for x in n)
def v(**k): return ''.join(f'{x}={n:09}\n' for x,n in k.items())
aib=lambda name='SHOP',oal=40: "X'"+H('DFSAIB  ')+'%08X'%128+H(' '*8)+H(name.ljust(8))+H(' '*16)+'%08X'%oal+"'"
AI=lambda fn,*x: call(fn,'A',*x,by='AIBTDLI')
idl=(1,"X'"+H('DFSAIB  ')+"00000080'",12); nam=lambda s:(21,f"'{s:8}'",8); oal=lambda n=40:(45,"X'%08X'"%n,4)
def a(row,kinds,what,parts,body,out,**k): c(row,kinds,what,parts,body,out,size=128,red=R,by='AIBTDLI' if 'CBLTDLI' not in body else 'CBLTDLI',**k)
AG=AI('GU','MSG','U-CUST')
a(10,'memory','AIBTDLI GU with only its input fields known',[idl,nam('SHOP'),oal()],AG+sh('ARET','AREAS','AUSE')+M6,v(ARET=0,AREAS=0,AUSE=6)+'001AAA\n'+S)
a(11,'memory','AIBLEN unknown',[(1,"'DFSAIB  '",8),nam('SHOP'),oal()],AG,'',used='A')
a(12,'memory','AIBOALEN unknown',[idl,nam('SHOP')],AG,'',used='A')
a(13,'both','7 known bytes of AIBRSNM1',(1,aib(),27),AG,'',used='A')
a(13,'both','7 known bytes of AIBID',(1,aib(),7),AG,'',used='A',sfx='id')
NO=AG+sh('ARET','AREAS')
a(14,'both','no PCB has the name, and all behind AIBRSNM1 is unknown',(1,aib('NOSUCH'),28),NO,v(ARET=0x104,AREAS=0x208)+S)
a(14,'both','AIBRSA1 stays unknown then',(1,aib('NOSUCH'),28),NO+'DISPLAY AADR.',v(ARET=0x104,AREAS=0x208)[:-1],used='AADR',at='DISPLAY',sfx='address')
Q9="'CUST    (CUSTNO  = 009)'"
a(15,'memory','AIBOAUSE is not set where nothing was given',[idl,nam('SHOP'),oal()],AI('GU','MSG',Q9)+sh('ARET')+'DISPLAY AUSE.',v(ARET=0x900)[:-1],used='AUSE',at='DISPLAY')
a(16,'both','XRST does not use AIBOALEN',(1,aib('IOPCB'),28),AI('XRST','N4','B14')+sh('ARET'),v(ARET=0)+S)
a(17,'memory','symbolic CHKP uses AIBOALEN',[idl,nam('IOPCB')],call('XRST','IOPCB','N4','B14')+AI('CHKP','N4','ID8'),'',used='A')
a(18,'both','SYNC, AIBOALEN unknown',(1,aib('IOPCB'),28),AI('SYNC')+sh('ARET'),'DL/I SYNC\n'+v(ARET=0)+S)
FIRST=OTHER("PRINTER1: 'FIRST'"); ISA=call('ISRT','ALTPCB','OK-SEG')
a(18,'both','PURG without an area, AIBOALEN unknown',(1,aib('ALT'),28),ISA+AI('PURG')+sh('ARET'),FIRST+'\n'+v(ARET=0)+S,sfx='purg')
RB=GU+"MOVE SPACES TO MSG.\n"+AI('ROLB','MSG')+sh('ARET')+'DISPLAY MSG(5:5).'
a(19,'both','ROLB with an area, 48 bytes of the AIB known',(1,aib('IOPCB'),48),RB,'DL/I ROLB\n'+v(ARET=0)+'HELLO\n'+S,msg=1)
a(19,'both','the same with 3 bytes of AIBOALEN',(1,aib('IOPCB'),47),RB,'',used='A',msg=1,sfx='less')
# SSA
def ssa(row,kinds,what,text,n,out,used=None,told=None,sfx='',more=(),shown="DISPLAY MSG(1:6).",db='  '):
    c(row,kinds,what,(1,f"'{text}'",n),call('GU','DBPCB','MSG','A',*more)+(shown if out else ''),out and out+'\n'+st(db=db),used=used,told=told,sfx=sfx)
ssa(20,'both','an SSA in 9 known bytes','CUST     ',9,'001AAA')
ssa(21,'both','the same in 8: byte 9 is missing','CUST     ',8,'',used='A')
CO11='DISPLAY MSG(1:11).'
ssa(22,'both','command code D and a blank, 11 bytes','CUST    *D ',11,'001AAA01xxx',more=('U-ORDER',),shown=CO11)
# Which segment comes is DLI-194: IMS disregards L at the root level (IMS 13 APIs p. 220), so 001AAA, and 002BBB is given.
c(22,'both','command codes in 16 bytes, read up to the blank',(1,"'CUST    *N-LFUV '",16),call('GU','DBPCB','MSG','A'),S,sfx='codes')
ssa(23,'both','command code D without the byte behind it','CUST    *D ',10,'',used='A',more=('U-ORDER',))
ssa(23,'both','command codes in 15 bytes','CUST    *N-LFUV ',15,'',used='A',sfx='codes')
ssa(24,'both','command code Q with its class, 12 bytes','CUST    *QA ',12,'001AAA')
ssa(25,'both','command code Q without its class','CUST    *QA ',10,'',used='A')
Q2='CUST    (CUSTNO  = 002)'
ssa(26,'both','a qualified SSA in 23 bytes',Q2,23,'002BBB')
ssa(27,'both','the same without the closing parenthesis',Q2,22,'',used='A')
ssa(27,'both','the same with one byte of the value less',Q2,21,'',used='A',sfx='value')
T1='CUST    (CUSTNO  = 001*CUSTNO  = 001)'; T2='CUST    (CUSTNO  = 009+CUSTNO  = 002)'
ssa(28,'both','two tests joined by *',T1,37,'001AAA')
ssa(28,'both','two tests joined by +',T2,37,'002BBB',sfx='or')
ssa(29,'both','the same with 36 bytes',T1,36,'',used='A')
ssa(29,'both','the same with 36 bytes',T2,36,'',used='A',sfx='or')
KE='ORDER   *C(00101)'
ssa(30,'both','the concatenated key in 17 bytes',KE,17,'01xxx',shown='DISPLAY MSG(1:5).')
ssa(31,'both','the same with 16 bytes',KE,16,'',used='A')
c(32,'both','the second SSA in 9 known bytes',(1,"'ORDER    '",9),call('GU','DBPCB','MSG','U-CUST','A')+'DISPLAY MSG(1:5).','01xxx\n'+S)
for s_,t,n,d in (('segment','NOSUCH  ',8,'AC'),('field','CUST    (NOSUCH  ',17,'AK'),('code','CUST    *Z',10,'AJ'),('operator','CUST    (CUSTNO  ??',19,'AJ'),('class','CUST    *Q9',11,'GL')):
    ssa(33,'both',f'an unknown {s_} settles the status {d}',t,n,'   |',sfx=s_,shown="DISPLAY MSG(1:3) '|'.",db=d)
for s_,t,n in (('name','CUST    ',8),('codes','CUST    *',9),('class','CUST    *Q',10)): ssa(34,'both','an SSA cut off where a right one goes on',t,n,'',used='A',sfx=s_)
ssa(35,'both','the independent AND','CUST    (CUSTNO  = 009#',23,'',told='not supported: the independent AND # in a segment search argument')
# Get
sta="DISPLAY DBPCB(11:2) '|'.\n"
c(36,'both','each Get into an area of which 1 byte is known',X1,call('GHU','DBPCB','A(1:20)','Q-CUST')+'DISPLAY A(1:6).\n'+sta+call('GNP','DBPCB','A(1:20)','U-ORDER')+'DISPLAY A(1:5).\n'+sta+call('GHNP','DBPCB','A(1:20)')+'DISPLAY A(3:6).\n'+sta+call('GN','DBPCB','A(1:20)')+'DISPLAY A(1:6).\n'+sta+call('GHN','DBPCB','A(1:20)')+sta+call('GU','DBPCB','A(1:20)','U-CUST')+'DISPLAY A(1:6).','001AAA\n  |\n01xxx\n  |\nNOTE-1\nGK|\n002BBB\nGA|\nGB|\n001AAA\n'+S)
c(37,'both','the byte behind the segment stays as it was',X1,call('GU','DBPCB','A','U-CUST')+'DISPLAY A(1:6).\nDISPLAY A(7:1).','001AAA',used='A',at='DISPLAY')
GE=call('GU','DBPCB','A',Q9)+"DISPLAY A(1:1) DBPCB(11:2)."
c(38,'both','GE leaves the known byte of the area',X1,GE,'XGE\n'+st(db='GE'))
c(38,'both','GE leaves the unknown bytes of the area',X1,GE+'\nDISPLAY A(2:1).','XGE',used='A',at='DISPLAY',sfx='next')
# ISRT
IS=call('ISRT','DBPCB','A','U-CUST'); G3=call('GU','DBPCB','MSG',"'CUST    (CUSTNO  = 003)'")
c(39,'both','ISRT of 6 known bytes',(1,"'003CCC'",6),IS+G3+M6,'003CCC\n'+S)
c(40,'both','ISRT of 5 known bytes',(1,"'003CCC'",5),IS,'',used='A')
QC=call('GU','DBPCB','MSG','Q-CUST')
IV=QC+call('ISRT','DBPCB','A','Q-CUST','U-NOTE'); W6="X'000657585941'"
c(41,'both','ISRT of a segment of variable length, LL 6',(1,W6,6),IV+QC+call('GNP','DBPCB','MSG','U-NOTE')*2+'DISPLAY MSG(3:4).','WXYA\n'+S)
c(42,'both','the same with 5 known bytes',(1,W6,5),IV,'',used='A')
c(42,'both','the same with a part of LL',(1,W6,1),IV,'',used='A',sfx='ll')
PA="X'"+H('003CCC')+"000657585941'"; IP=call('ISRT','DBPCB','A','D-CUST','U-NOTE')
c(43,'both','ISRT of a path: the second segment behind the first',(1,PA,12),IP+call('GU','DBPCB','MSG',"'CUST    *D(CUSTNO  = 003)'",'U-NOTE')+'DISPLAY MSG(1:6) MSG(9:4).','003CCCWXYA\n'+S)
c(44,'both','the same with 11 known bytes',(1,PA,11),IP,'',used='A')
c(45,'both','ISRT without an SSA does not ask for the area',X1,call('ISRT','DBPCB','A'),st(db='AJ'))
IQ=call('ISRT','DBPCB','A','Q-CUST')
c(46,'both','ISRT with a qualified last SSA, 5 bytes known',(1,"'003CCC'",5),IQ,'',used='A')
c(46,'both','the same with 6',(1,"'003CCC'",6),IQ,st(db='AJ'),sfx='whole')
G=lambda t:t.replace('"AP"','"G"')
RE=call('REPL','DBPCB','A')
c(47,'both','ISRT with PROCOPT=G, 5 bytes known',(1,"'003CCC'",5),IS,'',used='A',db=G)
c(47,'both','the same with 6',(1,"'003CCC'",6),IS,st(db='AM'),db=G,sfx='whole')
c(47,'both','REPL with PROCOPT=G, 5 bytes known',(1,"'001CCC'",5),GHU+RE,'',used='A',db=G,sfx='repl')
c(47,'both','the same with 6',(1,"'001CCC'",6),GHU+RE,st(db='AM'),db=G,sfx='repl-whole')
c(48,'both','ISRT from an area of 3 bytes',(1,"'003'",3),IS,st(db='V1'),size=3)
# REPL
c(49,'both','REPL of 6 known bytes',(1,"'001ZZZ'",6),GHU+RE+ROOT+M6,'001ZZZ\n'+S)
c(50,'both','REPL of 5 known bytes',(1,"'001ZZZ'",5),GHU+RE,'',used='A')
PO=call('GHU','DBPCB','MSG','D-CUST','U-ORDER'); GP=call('GU','DBPCB','MSG','D-CUST','U-ORDER')
c(51,'both','REPL of a path from 11 known bytes',(1,"'001ZZZ01yyy'",11),PO+RE+GP+CO11,'001ZZZ01yyy\n'+S)
c(52,'both','the same with 10',(1,"'001ZZZ01yyy'",10),PO+RE,'',used='A')
c(53,'memory','REPL with N does not ask for that segment',X1,PO+"MOVE A(20:6) TO MSG(1:6).\nMOVE '01yyy' TO MSG(7:5).\n"+call('REPL','DBPCB','MSG','N-CUST')+GP+CO11,'001AAA01yyy\n'+S)
PN=call('GHU','DBPCB','MSG','D-CUST','U-NOTE'); RN=call('REPL','DBPCB','MSG','N-NOTE')
c(54,'memory','REPL with N of a segment of variable length: only LL',X1,PN+"MOVE A(20:6) TO MSG(9:6).\nMOVE '001ZZZ' TO MSG(1:6).\n"+RN+call('GU','DBPCB','MSG','D-CUST','U-NOTE')+'DISPLAY MSG(1:6) MSG(9:6).','001ZZZNOTE-1\n'+S)
c(55,'memory','the same with a part of LL',X1,PN+"MOVE A(20:1) TO MSG(8:1).\nMOVE '001ZZZ' TO MSG(1:6).\n"+RN,'',used='MSG')
c(56,'both','REPL without a Get Hold',X1,RE,st(db='DJ'))
c(56,'both','DLET without a Get Hold',X1,call('DLET','DBPCB','A'),st(db='DJ'),sfx='dlet')
# DLET
GONE=call('GHU','DBPCB','MSG','Q-CUST'); DL=call('DLET','DBPCB','A')
c(57,'both','DLET does not ask for its area',X1,GHU+DL+sta+GONE,'  |\n'+st(db='GE'))
c(57,'both','DLET with PROCOPT=G',X1,GHU+DL,st(db='AM'),db=G,sfx='procopt')
NOO=call('GU','DBPCB','MSG','Q-CUST','U-ORDER'); DO=call('DLET','DBPCB','MSG','U-ORDER')
c(58,'memory','DLET of the second segment, the first unknown',X1,PO+'MOVE A(20:6) TO MSG(1:6).\n'+DO+sta+NOO,'  |\n'+st(db='GE'))
c(58,'memory','DLET of the second segment, itself unknown',X1,PO+'MOVE A(20:5) TO MSG(7:5).\n'+DO+sta+NOO,'  |\n'+st(db='GE'),sfx='itself')
c(59,'memory','DLET of the first segment, the second unknown',X1,PO+'MOVE A(20:5) TO MSG(7:5).\n'+call('DLET','DBPCB','MSG')+sta+GONE,'  |\n'+st(db='GE'))
c(60,'memory','DLET with a part, unknown bytes behind it',(1,"'001'",3),GHU+call('DLET','DBPCB','A(1:3)')+sta+GONE,'  |\n'+st(db='GE'))
c(60,'both','DLET with an item of 3 bytes',(1,"'001'",3),GHU+DL+sta+GONE,'  |\n'+st(db='GE'),size=3,sfx='item')
AD=GHU+AI('DLET','A(100:20)')+sh('ARET')+GONE
a(61,'memory','AIBTDLI DLET, the area unknown',[idl,nam('SHOP'),oal()],AD,v(ARET=0)+st(db='GE'))
a(61,'memory','the same with AIBOALEN 0: the argument is there',[idl,nam('SHOP'),oal(0)],AD,v(ARET=0)+st(db='GE'),sfx='length-0')
c(62,'both','DLET with OMITTED',X1,GHU+call('DLET','DBPCB','OMITTED'),'',told='DLET needs an I/O area')
c(63,'both','DLET without an area',X1,GHU+call('DLET','DBPCB'),'',told='DLET needs an I/O area')
# messages
AB="X'00090000"+H('ABCDE')+"'"
def io(t): return S+'\n'+OTHER('LTERM1'+t)
II=GU+call('ISRT','IOPCB','A'); IA=call('ISRT','ALTPCB','A')
c(64,'both','ISRT to the I/O PCB from 9 known bytes',(1,AB,9),II,io(": 'ABCDE'"),msg=1)
c(64,'both','ISRT to an alternate PCB',(1,AB,9),IA,S+'\n'+OTHER("PRINTER1: 'ABCDE'"),sfx='alternate')
c(65,'both','the same with 8 known bytes',(1,AB,8),II,'',used='A',msg=1)
c(65,'both','the same with a part of LL',(1,AB,1),II,'',used='A',msg=1,sfx='ll')
c(65,'both','to an alternate PCB with 8 known bytes',(1,AB,8),IA,'',used='A',sfx='alternate')
c(66,'memory','ZZ unknown',[(1,"X'0009'",2),(5,"'ABCDE'",5)],II,'',used='A',msg=1)
MO="'MYMOD   '"; IM=GU+call('ISRT','IOPCB','OK-SEG','A')
c(67,'both','MODNAME in 8 known bytes',(1,MO,8),IM,io(" MOD(MYMOD): 'FIRST'"),msg=1)
c(68,'both','MODNAME with 7 known bytes',(1,MO,7),IM,'',used='A',msg=1)
IO=call('ISRT','IOPCB','OK-SEG'); SEC=GU+IO+call('ISRT','IOPCB','OK-SEG','A')
c(68,'both','MODNAME with 7 known bytes for the second segment',(1,MO,7),SEC,'',used='A',msg=1,sfx='second')
c(68,'both','the same with 8',(1,MO,8),SEC,st(io='A5')+'\n'+OTHER("LTERM1: 'FIRST'"),msg=1,sfx='second-whole')
PU=ISA+call('PURG','ALTPCB','A')
c(69,'both','PURG with the next message in 9 known bytes',(1,AB,9),PU,FIRST+'\n'+S+'\n'+OTHER("PRINTER1: 'ABCDE'"))
c(70,'both','the same with 8: the first message has not gone out',(1,AB,8),PU,'',used='A')
PM=ISA+call('PURG','ALTPCB','OK-SEG','A')
c(71,'both','PURG with MODNAME in 8 known bytes',(1,MO,8),PM,FIRST+'\n'+S+'\n'+OTHER("PRINTER1 MOD(MYMOD): 'FIRST'"))
c(71,'both','the same with 7',(1,MO,7),PM,'',used='A',sfx='less')
c(72,'both','PURG with LL 3: the first message has not gone out',(1,"X'00030000'",40),PU,'',told='the I/O area of PURG does not start with its length LL, from 4 to 40')
c(73,'both','PURG without an area',X1,ISA+call('PURG','ALTPCB'),FIRST+'\n'+S)
c(74,'both','PURG to the I/O PCB with the next message',(1,AB,9),GU+IO+call('PURG','IOPCB','A'),S+'\n'+OTHER("LTERM1: 'FIRST'")+'\n'+OTHER("LTERM1: 'ABCDE'"),msg=1)
GI=call('GU','IOPCB','A')
c(75,'both','GU of the I/O PCB into an area of which 1 byte is known',X1,GI+'DISPLAY A(5:5).','HELLO\n'+S,msg=1)
c(75,'both','the byte behind the message',X1,GI+'DISPLAY A(5:5).\nDISPLAY A(10:1).','HELLO',used='A',at='DISPLAY',msg=1,sfx='behind')
c(76,'both','GN with no more segments leaves the area',X1,GU+call('GN','IOPCB','A')+'DISPLAY A(1:1).','X\n'+st(io='QD'),msg=1)
c(76,'both','and its unknown bytes',X1,GU+call('GN','IOPCB','A')+'DISPLAY IOPCB(11:2).\nDISPLAY A(2:1).','QD',used='A',at='DISPLAY',msg=1,sfx='next')
PR="'PRT2    '"; CH=call('CHNG','MODPCB','A')
SM="DISPLAY MODPCB(1:8) '|'."
c(77,'both','CHNG with the destination in 8 known bytes',(1,PR,8),CH+SM,'PRT2    |\n'+S)
c(78,'both','the same with 7',(1,PR,7),CH,'',used='A')
CA=call('CHNG','ALTPCB','A')
c(78,'both','for a PCB which is not modifiable',(1,PR,7),CA,'',used='A',sfx='fixed')
c(78,'both','the same with 8',(1,PR,8),CA,st(alt='A2'),sfx='fixed-whole')
c(79,'both','CHNG with an item of 4 bytes',(1,"'PRT2'",4),CH+SM,'PRT2    |\n'+S,size=4)
# CHKP, XRST
CI="'CHKP0001'"; CP="DL/I CHKP 'CHKP0001'\n"; XR=call('XRST','IOPCB','N4','B14')
CB=call('CHKP','IOPCB','A')
c(80,'both','CHKP with the ID in 8 known bytes',(1,CI,8),CB,CP+S)
c(81,'both','the same with 7',(1,CI,7),CB,'',used='A')
c(82,'both','CHKP with messages',(1,CI,8),GU+CB+'DISPLAY A(5:5).','AGAIN\n'+S,msg=1)
c(83,'both','CHKP with messages, a reply waiting, 1 byte of the ID',(1,CI,1),GU+IO+CB,'',used='A',msg=1)
CS=XR+call('CHKP','IOPCB','N4','A')
c(84,'both','symbolic CHKP with the ID in 8 known bytes',(1,CI,8),CS,CP+S)
c(84,'both','the first length and a saved area unknown',X1,XR+call('CHKP','IOPCB','A','ID8','N4','A'),CP+S,sfx='areas')
c(85,'both','symbolic CHKP with 7 bytes of the ID',(1,CI,7),CS,'',used='A')
CL=XR+call('CHKP','IOPCB','N4','ID8','A','MSG'); LE="X'00000028'"
c(86,'both','an area length of CHKP in 4 known bytes',(1,LE,4),CL,CP+S)
c(86,'both','the same with 3',(1,LE,3),CL,'',used='A',sfx='less')
c(86,'both','the second area length with 3 known bytes',(1,LE,3),XR+call('CHKP','IOPCB','N4','ID8','N4','MSG','A','MSG'),'',used='A',sfx='second')
XA=call('XRST','IOPCB','N4','A')
c(87,'both','XRST with 14 known blanks',(1,'SPACES',14),XA,S)
c(87,'both','the same with 13',(1,'SPACES',13),XA,'',used='A',sfx='less')
c(88,'both','the first length of XRST unknown',(1,'SPACES',1),call('XRST','IOPCB','A','B14'),S)
c(88,'both','a saved area of XRST unknown',(1,'SPACES',1),call('XRST','IOPCB','N4','B14','N4','A'),S,sfx='area')
XL=call('XRST','IOPCB','N4','B14','A','MSG')
c(89,'both','an area length of XRST in 4 known bytes',(1,LE,4),XL,S)
c(89,'both','the same with 3',(1,LE,3),XL,'',used='A',sfx='less')
LO=call('LOG','IOPCB','A'); L9="X'00090000A0"+H('ABCD')+"'"
c(90,'both','LOG of 9 known bytes',(1,L9,9),LO,"DL/I LOG X'A0' 'ABCD'\n"+S)
c(90,'both','LOG with the code 21',(1,L9.replace('A0','21'),9),LO,st(io='GL'),sfx='code')
c(91,'both','LOG of 8 known bytes',(1,L9,8),LO,'',used='A')
c(91,'both','LOG with a part of LL',(1,L9,1),LO,'',used='A',sfx='ll')
c(92,'both','DEQ with its class in 1 known byte',(1,"'B'",1),call('DEQ','IOPCB','A'),S)
c(92,'both','DEQ with an unknown class',(1,"'B'",1),call('DEQ','IOPCB','A(2:1)'),'',used='A',sfx='unknown')
c(93,'both','ROLB into an area of which 1 byte is known',X1,GU+call('ROLB','IOPCB','A')+'DISPLAY A(5:5).','DL/I ROLB\nHELLO\n'+S,msg=1)
c(94,'both','SYNC with a third argument',X1,call('SYNC','IOPCB','A'),'DL/I SYNC\n'+S)
c(94,'both','GU to an alternate PCB',X1,call('GU','ALTPCB','A'),st(alt='AD'),sfx='ad')
c(95,'both','INQY',X1,call('INQY','IOPCB','A'),'',told='not supported: the call INQY of DL/I')
GA=call('GU','DBPCB','A','U-CUST')
c(96,'both','a status of the description: the area unknown',X1,GA,st(db='AO'),extra=AO)
GS=call('GU','DBPCB','MSG','A')
c(97,'both','a status of the description: the segment in 8 known bytes',(1,"'CUST    '",8),GS,st(db='AO'),extra=AO)
c(97,'both','the same with 7',(1,"'CUST    '",7),GS,'',used='A',extra=AO,sfx='less')
XX=call('XXXX','DBPCB','MSG','A')
c(98,'both','a function which is none, the SSA unknown',X1,XX,st(db='AD'))
c(98,'both','the same with an entry for another call',X1,XX,'',used='A',extra=AO,sfx='entry')
c(98,'memory','an entry can have any function, so all of it is asked for',(1,"'XX'",2),"CALL 'CBLTDLI' USING A(1:2) DBPCB MSG U-CUST.\n",'',used='A',extra=AO,sfx='function')
# which call
c(99,'both','the name in small letters',X1,"MOVE 'GU' TO FN.\nCALL 'cbltdli' USING FN IOPCB A.\nDISPLAY A(5:5).",'HELLO\n'+S,msg=1,by='cbltdli')
c(99,'read','the name in an item',X1,"MOVE 'GU' TO FN.\nCALL NM USING FN IOPCB A.\nDISPLAY A(5:5).",'HELLO\n'+S,msg=1,sfx='item',java='no')
c(99,'memory','the name in an item',X1,"MOVE 'GU' TO FN.\nCALL NM USING FN IOPCB A.\nDISPLAY A(5:5).",'HELLO\n'+S,msg=1,sfx='item')
c(100,'both','an answer of [[calls]] has the name',X1,GA,'',used='A',extra='[[calls]]\nprogram = "CBLTDLI"\n')
OWN="END PROGRAM M.\nIDENTIFICATION DIVISION. PROGRAM-ID. CBLTDLI. DATA DIVISION. LINKAGE SECTION. 01 F PIC X(4). 01 G PIC X. 01 R PIC X(40). PROCEDURE DIVISION USING F G R.\nDISPLAY 'OWN'. GOBACK.\nEND PROGRAM CBLTDLI.\n"
OC="MOVE 'GU' TO FN.\nCALL 'CBLTDLI' USING FN DBPCB A.\n"
c(101,'read','a program of the source has the name',X1,OC,'',java='no',used='A',at="CALL 'CBLTDLI'",tail=OWN)
c(101,'read','the same with known bytes',(1,"'X'",40),OC,'OWN\n'+S,java='no',tail=OWN,sfx='whole')
EN="END PROGRAM M.\nIDENTIFICATION DIVISION. PROGRAM-ID. OTHER. DATA DIVISION. LINKAGE SECTION. 01 F PIC X(4). 01 G PIC X. 01 R PIC X(40). PROCEDURE DIVISION.\nGOBACK.\nENTRY 'CBLTDLI' USING F G R. DISPLAY 'ENTRY'. GOBACK.\nEND PROGRAM OTHER.\n"
c(102,'memory','an entry point has the name',X1,"CALL 'OTHER'.\nMOVE 'GU' TO FN.\nCALL 'CBLTDLI' USING FN DBPCB A.\n",'ENTRY\n'+S,java='not supported in Java yet: ENTRY CBLTDLI',tail=EN)
CIC='''IDENTIFICATION DIVISION. PROGRAM-ID. M. DATA DIVISION.
WORKING-STORAGE SECTION. 01 P POINTER. 01 ST PIC X(4) COMP-5. 01 FN PIC X(4) VALUE 'GU'. 01 MSG PIC X(40) VALUE SPACES.
LINKAGE SECTION. 01 A PIC X(40).
PROCEDURE DIVISION.
CALL "CBL_ALLOC_MEM" USING P BY VALUE 40 0 RETURNING ST SET ADDRESS OF A TO P.
%sCALL 'CBLTDLI' USING FN MSG A.
EXEC CICS RETURN END-EXEC.
'''
CT=HEAD.replace('mode = "single"','psb = "P"').replace('[ims]','[cics]\n[ims]')
c(103,'memory','in a program for CICS',X1,'','',used='A',special=CIC%'',java='not supported in Java: EXEC CICS',inp=CT)
c(103,'memory','the same with known bytes',X1,'','',told="not supported: CALL 'CBLTDLI' in CICS, which schedules the PSB",special=CIC%'MOVE SPACES TO A.\n',java='not supported in Java: EXEC CICS',inp=CT,sfx='whole')
NOI='''IDENTIFICATION DIVISION. PROGRAM-ID. M. ENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F1 ASSIGN TO F1.
DATA DIVISION. FILE SECTION. FD F1 RECORDING MODE V RECORD VARYING FROM 1 TO 40 DEPENDING L. 01 A PIC X(40).
WORKING-STORAGE SECTION. 01 L PIC 9(4) COMP. 01 FN PIC X(4) VALUE 'GU'. 01 MSG PIC X(40) VALUE SPACES.
PROCEDURE DIVISION.
OPEN OUTPUT F1 MOVE 1 TO L MOVE 'X' TO A(1:1) WRITE A CLOSE F1 OPEN INPUT F1 READ F1.
%sCALL 'CBLTDLI' USING FN MSG A.
GOBACK.
'''
NT='format = 1\nfiles = { F1 = "a.dat" }\n'
c(104,'read','a description without ims',X1,'','',used='A',special=NOI%'',inp=NT)
c(104,'read','the same with known bytes',X1,'','',told='there is no program "CBLTDLI"',special=NOI%'MOVE SPACES TO A.\n',inp=NT,sfx='whole')
BC="MOVE 'GU' TO FN.\nCALL 'CBLTDLI' USING FN DBPCB MSG BY CONTENT %s.\n"+M6; C9=(1,"'CUST     '",9)
c(105,'memory','an SSA BY CONTENT: the copy carries what is unknown',C9,BC%'A','001AAA\n'+S)
c(106,'both','an SSA BY CONTENT of 9 known bytes',C9,BC%'A(1:9)','001AAA\n'+S)
c(107,'read','an SSA BY CONTENT of a record whose rest is undefined',C9,BC%'A','',used='A')
c(108,'both','ISRT of A(1:9)',(1,AB,9),GU+call('ISRT','IOPCB','A(1:9)'),io(": 'ABCDE'"),msg=1)
TA='01 AT REDEFINES A. 05 T PIC X(20) OCCURS 2.'; IT=GU+call('ISRT','IOPCB','T(1)')
c(109,'both','ISRT of a table element',(1,AB,9),IT,io(": 'ABCDE'"),msg=1,red=TA)
c(109,'both','the same with 8 known bytes',(1,AB,8),IT,'',used='T',msg=1,red=TA,sfx='less')
c(110,'both','the area and the SSA in one record',C9,call('GU','DBPCB','SEG','S')+'DISPLAY SEG.','001AAA\n'+S,red='01 AB REDEFINES A. 05 S PIC X(9). 05 PIC X(11). 05 SEG PIC X(6). 05 X PIC X(14).')
c(111,'both','one item as area and as SSA',C9,call('GU','DBPCB','A','A')+'DISPLAY A(1:6).','001AAA\n'+S)
SU="END PROGRAM M.\nIDENTIFICATION DIVISION. PROGRAM-ID. SUBR. DATA DIVISION. WORKING-STORAGE SECTION. 01 I PIC X(4) VALUE 'ISRT'.\nLINKAGE SECTION. 01 PC PIC X(12). 01 R PIC X(40). PROCEDURE DIVISION USING PC R.\nCALL 'CBLTDLI' USING I PC R. GOBACK.\nEND PROGRAM SUBR.\n"
c(112,'memory','an item of LINKAGE of a called program',(1,AB,9),"CALL 'SUBR' USING ALTPCB A.",S+'\n'+OTHER("PRINTER1: 'ABCDE'"),tail=SU)
c(112,'memory','the same with 8 known bytes',(1,AB,8),"CALL 'SUBR' USING ALTPCB A.",'',used='R',tail=SU,sfx='less')
c(113,'both','SYNC with OMITTED',X1,"MOVE 'SYNC' TO FN.\nCALL 'CBLTDLI' USING FN IOPCB OMITTED.",'DL/I SYNC\n'+S,java='not supported in Java: CALL with OMITTED')
c(114,'memory','one unknown byte with UCA072 accepted',(1,"X'00090000"+H('ABCD')+"'",8),II,io(": X'4142434400'"),told='low-values is used, which no manual guarantees',msg=1,accept='UCA072')
# short items, unknown bytes behind them
def mem(row,what,text,n,body,out,**k): c(row,'memory',what,(1,text,n),body,out,**k)
FU=lambda n: f"CALL 'CBLTDLI' USING A(1:{n}) DBPCB MSG U-CUST.\n"
mem(115,'the function GU in a part of 2 bytes',"'GU'",2,FU(2),'',used='A')
mem(116,'the function XX in a part of 2 bytes',"'XX'",2,FU(2),st(db='AD'))
mem(116,'the function gu in small letters is none',"'gu'",2,FU(2),st(db='AD'),sfx='small')
c(116,'memory','the same by AIBTDLI, AIBOALEN unknown',[idl,nam('SHOP'),(100,"'XX'",2)],"CALL 'AIBTDLI' USING A(100:2) A MSG.\n"+sh('ARET'),v(ARET=0x900)+st(db='AD'),size=128,red=R,by='AIBTDLI',sfx='aib')
GX=lambda n: call('GU','DBPCB','MSG',f'A(1:{n})')
for s_,t,n in (('name','CUST',4),('byte-9','CUST    ',8),('parenthesis','CUST    (CUSTNO  = 002',22),('class','CUST    *Q',10)): mem(117,'an SSA cut off in a short item',f"'{t}'",n,GX(n),'',used='A',sfx=s_)
mem(115,'the function GU and one blank in a part of 3 bytes',"'GU '",3,FU(3),'',used='A',sfx='blank')
for s_,t in (('blanks','CUST  '),('small','cust')): c(117,'memory','a gap in the segment name, whose first bytes fit one, and byte 9 is known',[(1,f"'{t}'",len(t)),(9,"' '",1)],GX(9),'',used='A',sfx=s_)
for s_,t,n,d in (('segment','NOSU',4,'AC'),('field','CUST    (NOSU',13,'AK'),('operator','CUST    (CUSTNO  ?',18,'AJ')): mem(118,f'the known part fits no {s_}',f"'{t}'",n,GX(n),st(db=d),sfx=s_)
mem(119,'ISRT of a message from 4 bytes with LL 9',"X'00090000'",4,GU+call('ISRT','IOPCB','A(1:4)'),'',used='A',msg=1)
mem(119,'PURG of a message from 4 bytes with LL 9: the first message has not gone out',"X'00090000'",4,ISA+call('PURG','ALTPCB','A(1:4)'),'',used='A',sfx='purg')
mem(119,'LOG from 5 bytes with LL 9',"X'00090000A0'",5,call('LOG','IOPCB','A(1:5)'),'',used='A',sfx='log')
mem(119,'ISRT of a segment from 4 of 6 bytes',"'003C'",4,call('ISRT','DBPCB','A(1:4)','U-CUST'),'',used='A',sfx='segment')
mem(119,'REPL of a segment from 4 of 6 bytes',"'001Z'",4,GHU+call('REPL','DBPCB','A(1:4)'),'',used='A',sfx='repl')
C4="'CHK1'"
mem(180,'the ID of CHKP in 4 bytes',C4,4,call('CHKP','IOPCB','A(1:4)'),'',used='A')
mem(180,'the ID of a symbolic CHKP in 4 bytes',C4,4,XR+call('CHKP','IOPCB','N4','A(1:4)'),'',used='A',sfx='symbolic')
mem(180,'the ID of CHKP with messages in 4 bytes',C4,4,GU+IO+call('CHKP','IOPCB','A(1:4)'),'',used='A',msg=1,sfx='messages')
mem(180,'the destination of CHNG in 4 bytes',"'PRT2'",4,call('CHNG','MODPCB','A(1:4)'),'',used='A',sfx='chng')
mem(180,'MODNAME in 5 bytes',"'MYMOD'",5,GU+call('ISRT','IOPCB','OK-SEG','A(1:5)'),'',used='A',msg=1,sfx='modname')
mem(181,'an area length of XRST in 2 bytes',"X'0028'",2,call('XRST','IOPCB','N4','B14','A(1:2)','MSG'),'',used='A')
mem(181,'an area length of CHKP in 2 bytes',"X'0028'",2,XR+call('CHKP','IOPCB','N4','ID8','A(1:2)','MSG'),'',used='A',sfx='chkp')
# without an I/O area
c(182,'both','GU without an area, no more messages',X1,GU+GU+IO+call('GU','IOPCB'),OTHER("LTERM2: 'FIRST'")+'\n'+st(io='QC'),msg=1)
c(183,'both','GN without an area, no more segments',X1,GU+call('GN','IOPCB'),st(io='QD'),msg=1)
c(184,'both','GN without an area before GU',X1,call('GN','IOPCB'),st(io='QE'),msg=1)
c(185,'both','GU without an area and without messages',X1,call('GU','IOPCB'),st(io='AL'))
c(185,'both','GN without an area and without messages',X1,call('GN','IOPCB'),st(io='AL'),sfx='gn')
c(186,'both','GU without an area, a message there and a reply waiting',X1,GU+IO+call('GU','IOPCB'),'',told='GU needs an I/O area',msg=1)
TW=MSG.replace('text = "HELLO"','segments = ["HELLO", "MORE"]')
c(186,'both','GN without an area, a segment there',X1,GU+call('GN','IOPCB'),'',told='GN needs an I/O area',extra=TW,sfx='gn')
# LL of a segment
for h in ('0000','0001','0003','000D','0029'): c(187,'both',f"ISRT, only LL known: X'{h}'",(1,f"X'{h}'",2),IV,st(db='V1'),sfx='ll-'+h.lower())
c(188,'both','PROCOPT=G, LL 1',(1,"X'0001'",2),IV,st(db='AM'),db=G)
c(188,'both','PROCOPT=G, LL 41',(1,"X'0029'",2),IV,st(db='V1'),db=G,sfx='long')
SB=lambda t:t.replace('length = [4, 12] },','length = [4, 12] },\n  { name = "SUB", parent = "NOTE", length = 2 },').replace('"NOTE-1"],','"NOTE-1"], ["SUB", "S1"],')
c(189,'both','LL 1 and a segment below it',(1,"X'0001'",2),QC+call('ISRT','DBPCB','A','Q-CUST','D-NOTE','U-SUB'),st(db='V1'),db=SB)
AR="MOVE '001ZZZ' TO MSG(1:6).\nMOVE A(1:8) TO MSG(7:8).\n"
for h in ('0000','0001'): mem(190,f"REPL with N, only LL known: X'{h}'",f"X'{h}'",2,PN+AR+RN+sta+ROOT+M6,'  |\n001ZZZ\n'+S,sfx='ll-'+h)
mem(190,'REPL with N, LL 41',"X'0029'",2,PN+AR+RN+sta+ROOT+M6,'V1|\n001AAA\n'+S,sfx='ll-0029')
PS=call('GHU','DBPCB','MSG','D-CUST','D-NOTE','U-SUB')
mem(190,'the segment behind one with N and LL 1 begins 1 byte behind its start',"X'00015A'",3,PS+AR+RN+sta+call('GU','DBPCB','MSG','Q-CUST','U-NOTE','U-SUB')+"IF MSG(1:2) = X'015A' DISPLAY 'SUB'.",'  |\nSUB\n'+S,db=SB,sfx='behind')
mem(190,'and is asked for whole',"X'00015A'",2,PS+AR+RN,'',used='MSG',db=SB,sfx='behind-less')
RP=call('REPL','DBPCB','MSG')
mem(191,'REPL without N, LL 1',"X'0001'",2,PN+AR+RP+sta+ROOT+M6,'V1|\n001AAA\n'+S)
mem(191,'REPL without N, LL 41',"X'0029'",2,PN+AR+RP+sta+ROOT+M6,'V1|\n001AAA\n'+S,sfx='long')
a(192,'memory','AIBREASN stays after GE',(1,aib(),48),'MOVE 7 TO AREAS.\n'+AI('GU','MSG',Q9)+sh('ARET','AREAS'),v(ARET=0x900,AREAS=7)+st(db='GE'))
HO=(MEMORY%dict(size=40,red='')).split('LINKAGE SECTION.')[0]
HO='''$set hostfd
IDENTIFICATION DIVISION. PROGRAM-ID. M. ENVIRONMENT DIVISION. INPUT-OUTPUT SECTION. FILE-CONTROL. SELECT F1 ASSIGN TO F1.
DATA DIVISION. FILE SECTION. FD F1 RECORD VARYING FROM 1 TO 40 DEPENDING L. 01 A PIC X(40).
WORKING-STORAGE SECTION. 01 L PIC 9(4) COMP.
'''+ITEMS+'LINKAGE SECTION.\n'+PCBS+'''PROCEDURE DIVISION USING IOPCB ALTPCB MODPCB DBPCB.
OPEN OUTPUT F1 MOVE 40 TO L MOVE 'CUST    (CUSTNO  = 002)' TO A WRITE A MOVE 12 TO L MOVE 'CUST    (CUS' TO A WRITE A CLOSE F1 OPEN INPUT F1 READ F1 READ F1.
'''+GS+LAST
c(193,'memory','the number of the warning is that of the reads which met a mark',X1,'',st(db='AK'),told='(reached 1 times)',special=HO,accept='UFI039,UFI040,UFI041')
have={x[0] for x in ALL}; assert set(rows)-have=={'DLI-194'} and have<=set(rows),(set(rows)-have,have-set(rows))
ids=[(x[0],x[1],x[2]) for x in ALL]; assert len(set(ids))==len(ids),[i for i in ids if ids.count(i)>1]
for r,row in rows.items():
    ks={x[1] for x in ALL if x[0]==r}
    if not ks: continue
    if '(both kinds)' in row[1]: assert ks=={'read','memory'},r
if __name__=='__main__':
    parts={'ims':HEAD,'messages':MSG,'items':ITEMS,'pcbs':PCBS,'end':LAST}
    text=''.join(re.sub(r'(PIC X\(\d+\)\.) +\n',r'\1\n',x[4]) for x in ALL)
    for n,p in parts.items(): text=text.replace('\n'+p,'\n@'+n+'\n')
    pre=''.join(f'@@ {n}\n{p}' for n,p in parts.items())
    assert '=== ' not in pre
    open(W+'apps/cobaltite-cli/tests/dli_cases.txt','w').write(pre+text)
    T='apps/cobaltite-cli/tests/dli_cases.rs::dli_cases'
    lines=[open(W+'design/cases/dli.tsv').readline().rstrip('\n')]
    for r,row in rows.items():
        row=row+['']*(9-len(row))
        if r in have: row[4:9]=['yes','yes','no',T,'refused' if all(x[3] for x in ALL if x[0]==r) else 'ok']
        lines.append('\t'.join(row))
    open(W+'design/cases/dli.tsv','w').write('\n'.join(lines)+'\n')
    print(len(ALL),'cases')
