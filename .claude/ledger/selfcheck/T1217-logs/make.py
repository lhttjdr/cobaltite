# rows, programs (format of file_cases.txt) and the matrix of T1217; the expected bytes come from the rules below, written from the pages
import os,re,json
WT='/home/demo/Workspaces/koopa-rs-t1217-plain-write/'; L='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/'
P='HRLHLHPDFC0E (ED 2.1 en); system-reference-2-54 (COBOL for UNIX 5.0)'
NOPAGE='; the bytes of the phrase and the x"0A" at CLOSE: ours, as no page tells them'
VAR='ours: no page tells the bytes of ADVANCING in a file of variable format; '+P
def new(ops,area,closes=True):
    b='';inl=False
    for o in ops:
        rec,ph=o
        if rec=='CLOSE': b+='\n' if inl else ''; inl=False; continue
        if ph is None: b+=(rec+' '*area)[:area] if len(rec)<area else rec; continue
        k,n=ph[:2]; m='\x0c' if n=='P' else '\r' if n==0 else '\n'*n
        b+= m+rec if k=='A' else rec+m; inl= k=='A' or n==0
    return b+('\n' if inl else '')
def old(ops):   # today: a record without the phrase as AFTER 1
    return new([(r,p if p or r=='CLOSE' else ('A',1)) for r,p in ops],0)
esc=lambda b:b.replace('\n','\\n').replace('\r','\\r').replace('\x0c','\\x0c').replace('\x00','\\0')
def txt(p):
    if p is None: return ''
    if len(p)==3: return p[2]
    return ('after ' if p[0]=='A' else 'before ')+('page' if p[1]=='P' else str(p[1]))
HEAD='identification division.\nprogram-id. M.\nenvironment division.\n%sinput-output section.\nfile-control.\nselect f assign to "f.dat"%s file status is s.\ndata division.\nfile section.\nfd f%s.\n%s\nworking-storage section.\n01 s pic xx.\n01 n pic 9 value 2.\n01 k pic 9 value 1.\nprocedure division.\n'
def prog(ops,fd='',recs='01 r pic x(4).',names='',org='',extra='',seq=False):
    s=HEAD%(names,org,fd,recs)+'open output f\n'
    for r,p in ops:
        if r=='CLOSE': s+='close f open extend f\n'; continue
        item='r' if len(r)==4 else 'r8'
        s+='move "%s" to %s write %s%s\n'%(r.rstrip(),item,item,' '+txt(p) if p else '')
    return s+extra+'close f\ndisplay s\ngoback.\n'
A,B='A','B'; rows=[]; cases=[]; mx=[]
def row(n,name,sit,ops,area=4,src=None,want=None,defect=True,out='00',body=None,told=None,ways=('yes','yes','yes'),state=None,dialect='MF',args='',fname='f.dat',**k):
    want=new(ops,area) if want is None else want
    body=body or prog(ops,**k)
    st=state or('defect' if defect else 'no-test')
    w=[('yes' if st=='defect' else 'read') if x=='yes' else x for x in ways]
    exp=('status 0, shown: %s'%out.replace('\n',' / ')+(', file %s: %s'%(fname,esc(want)) if fname else '')) if want!='REFUSED' else 'refused: '+told
    rows.append(['FILES-%d'%n,('MF' if dialect=='MF' else dialect)+': '+sit,exp,src or P+NOPAGE]+w+['',st])
    cases.append('=== FILES-%d %s: %s (%s)\n--- status %s dialect %s run %s compiled %s java %s\n%s--- source\n%s%s'%(n,name,sit,'HRLHLHPDFC0E system-reference-2-54','0' if want!='REFUSED' else 'stops',dialect,*ways,args,body,('--- out\n%s\n'%out+('--- file %s %s\n'%(fname,esc(want)) if fname else '')) if want!='REFUSED' else '--- out\n--- told %s\n'%told))
aa,bb,cc='AA  ','BB  ','CC  '
O={'plain, BEFORE 1, plain':(B,1),'plain, AFTER 1, plain':(A,1),'plain, BEFORE 2, plain':(B,2),'plain, AFTER 2 by an item, plain':(A,2,'after advancing n lines'),'plain, BEFORE PAGE, plain':(B,'P'),'plain, AFTER PAGE, plain':(A,'P'),'plain, AFTER 0, plain':(A,0),'plain, BEFORE 0, plain':(B,0)}
n=1170
for t,p in O.items(): row(n,'plain-'+t.split(', ')[1].lower().replace(' ','-'),'a record sequential file on disk, WRITE without and with the phrase: '+t,[(aa,None),(bb,p),(cc,None)]); n+=1
row(1178,'plain-between-after','AFTER 1, plain, AFTER 1',[(aa,(A,1)),(bb,None),(cc,(A,1))])
row(1179,'plain-between-before','BEFORE 1, plain, BEFORE 1',[(aa,(B,1)),(bb,None),(cc,(B,1))])
row(1180,'plain-last-after','AFTER 1, plain and CLOSE: the x"0A" at CLOSE stays',[(aa,(A,1)),(bb,None)])
row(1181,'plain-name','plain, AFTER a mnemonic-name for C01 (as AFTER 1, prdevc), plain',[(aa,None),(bb,(A,1,'after advancing topp')),(cc,None)],names='configuration section.\nspecial-names. c01 is topp.\n')
row(1182,'plain-unreached','plain, plain; a WRITE with the phrase is not reached: the file without it',[(aa,None),(bb,None)],extra='if k = 9 write r after 1 end-if\n',src=P)
row(1183,'plain-from','WRITE FROM without the phrase, AFTER 1, WRITE FROM',[(aa,None),(bb,(A,1)),(cc,None)],body=prog([]).replace('open output f\n','open output f\nwrite r from "AA" write r from "BB" after 1 write r from "CC"\n'))
row(1184,'plain-extend','plain, AFTER 1, CLOSE, OPEN EXTEND, plain',[(aa,None),(bb,(A,1)),('CLOSE',None),(cc,None)])
row(1185,'only-phrases','AFTER 1 and BEFORE 1 alone: as before',[(aa,(A,1)),(bb,(B,1))],defect=False,src='ours: no page tells the bytes of the phrase')
R8='01 r8 pic x(8).\n01 r pic x(4).'
for m,(t,fd) in enumerate([('01 of 4 and 8',''),('RECORDING MODE F',' recording mode f'),('RECORD CONTAINS 4 TO 8',' record contains 4 to 8')]):
    row(1186+m,'plain-lengths-%d'%m,'records of 4 and 8 bytes, %s: the plain record is the record area, 8 bytes; that with AFTER 1 has its own 4'%t,[(aa,None),(bb,(A,1)),('LONGCCCC',None),(aa,None)],8,fd=fd,recs=R8,body=prog([(aa,None),(bb,(A,1)),('LONGCCCC',None),(aa,None)],fd=fd,recs=R8).replace('move "AA" to r write r\n','move spaces to r8 move "AA" to r write r\n'))
row(1189,'plain-rest-of-area','a record of 4 in an area of 8: the bytes behind it are those of the area',[],want='ABCDefgh\nXX  xxxxABCD'.replace('XX  xxxxABCD','XX  \nABCDefgh\n'),recs=R8,src='HRLHLHPDFC0E (ED 2.1 en): "the entire record area is written to the file"'+NOPAGE,
  body=prog([],recs=R8).replace('open output f\n','open output f\nmove "ABCDefgh" to r8 write r\nmove "XX" to r write r after 1\nmove "ABCDefgh" to r8 write r\n'),)
rows[-1][2]='status 0, shown: 00, file f.dat: ABCDefgh\\nXX  ABCDefgh\\n'; cases[-1]=cases[-1].replace('ABCDefgh\\nXX  \\nABCDefgh\\n','ABCDefgh\\nXX  ABCDefgh\\n')
row(1190,'plain-depending','OCCURS DEPENDING ON in a file of RECORDING MODE F with a phrase which is not reached: the record area, as without the phrase',[],want='ABCDEFGH',src=P,fd=' recording mode f',recs='01 r8 pic x(8).\n01 t. 05 c pic x occurs 1 to 6 depending on n.',body=prog([],fd=' recording mode f',recs='01 r8 pic x(8).\n01 t. 05 c pic x occurs 1 to 6 depending on n.',extra='if k = 9 write r8 after 1 end-if\n').replace('open output f\n','open output f\nmove "ABCDEFGH" to r8 write t\n'))
for m,(t,fd,pre) in enumerate([('RECORDING MODE V',' recording mode v',''),('$SET RECMODE"V"','','$SET RECMODE"V"\n'),('RECORD VARYING FROM 1 TO 4 DEPENDING ON',' record varying from 1 to 4 depending on n','')]):
    v=t.startswith('RECORD VAR'); ops=[(aa,None),(bb,(B,1)),(cc,None)]; w=old([(r.strip() if v else r,p) for r,p in ops])
    row(1191+m,'variable-%d'%m,t+': plain, BEFORE 1, plain: as before, a new line before each plain record, and no header',ops,want=w,defect=False,src=VAR,body=pre+prog(ops,fd=fd))
row(1194,'variable-unreached','RECORDING MODE V, plain, plain; the phrase is not reached: as before; OPEN INPUT of the file by the same description in another program: 39',[],want='\nAA  \nBB  \n',defect=False,src=VAR,out='00\n39',body=prog([(aa,None),(bb,None)],fd=' recording mode v',extra='if k = 9 write r after 1 end-if\n').replace('close f\ndisplay s\ngoback.\n','close f\ndisplay s\ncall "R"\ngoback.\nend program M.\n')+'identification division.\nprogram-id. R.\nenvironment division.\ninput-output section.\nfile-control.\nselect g assign to "f.dat" file status is s.\ndata division.\nfile section.\nfd g recording mode v.\n01 q pic x(4).\nworking-storage section.\n01 s pic xx.\nprocedure division.\nopen input g display s goback.\nend program R.\n')
rows[-1][2]=rows[-1][2].replace('\n39',' / 39')
row(1195,'plain-linage','LINAGE IS 5: plain, AFTER 1, plain: each plain record on a new line, as before; LINAGE-COUNTER 4',[],want='\nAA  \nBB  \nCC  \n',out='4\n00',defect=False,src='HRLHLHPDF40E (VC 11.0 ja): LINAGE-COUNTER; ours: the bytes',body=prog([(aa,None),(bb,(A,1)),(cc,None)],fd=' linage is 5 lines',extra='display linage-counter\n'))
rows[-1][2]=rows[-1][2].replace('4\n00','4 / 00')
row(1196,'plain-printer','ASSIGN TO PRINTER with a name: plain, AFTER 1, plain: the plain record is AFTER 1, as before',[],want='\r\nAA\r\nBB\r\nCC\r',defect=False,src='HRLHLHPDFC0E (ED 2.1 en); fhorgs (Net Express 3.1)',body=prog([(aa,None),(bb,(A,1)),(cc,None)]).replace('assign to "f.dat"','assign to printer "f.dat"'))
row(1197,'plain-ebcdic','CHARSET"EBCDIC": plain, AFTER 1, plain: as before, the whole file in ASCII and the plain record as AFTER 1',[],want='\nAA  \nBB  \nCC  \n',defect=False,ways=('yes','yes','no'),args='--- not yet EBCDIC data\n',src='ours: without the phrase the file is in EBCDIC, with it in ASCII (prnals (Object COBOL 4.1), 8.11.1, of text files and printers): no page tells it for such a file',body='$SET CHARSET"EBCDIC"\n'+prog([(aa,None),(bb,(A,1)),(cc,None)]))
row(1198,'plain-read','plain, BEFORE 1, plain, read by another program with records of 4: the first two are whole',[],want='AA  BB  \nCC  ',out='00\nAA  \nBB  ',body=prog([(aa,None),(bb,(B,1)),(cc,None)]).replace('close f\ndisplay s\ngoback.\n','close f\ndisplay s\ncall "R"\ngoback.\nend program M.\n')+'identification division.\nprogram-id. R.\nenvironment division.\ninput-output section.\nfile-control.\nselect g assign to "f.dat".\ndata division.\nfile section.\nfd g.\n01 q pic x(4).\nprocedure division.\nopen input g read g display q read g display q close g goback.\nend program R.\n')
rows[-1][2]=rows[-1][2].replace('\n',' / ')
def two(p1,p2,fd='',rec='01 r pic x(4).',glob=False):
    f='select f assign to "f.dat".\ndata division.\nfile section.\nfd f %s%s.\n%s\n'%('global' if glob else 'external',fd,rec)
    h='identification division.\nprogram-id. %s.\n'
    e='environment division.\ninput-output section.\nfile-control.\n'
    a=h%'M'+e+f+'procedure division.\nopen output f\nmove "AA" to r write r%s\ncall "X"\nmove "CC" to r write r%s\nclose f display "00" goback.\n'%(p1,p1)
    x=h%'X'+('' if glob else e+f)+'procedure division.\nmove "BB" to r write r%s goback.\nend program X.\n'%p2
    return a+x+'end program M.\n' if glob else a+'end program M.\n'+x
row(1199,'global-outer-plain','a GLOBAL file: the outer program without the phrase, the contained one BEFORE 1',[],want='AA  BB  \nCC  ',body=two('',' before 1',glob=True))
row(1200,'global-inner-plain','the other way round, with AFTER 1',[],want='\nAA  BB  \nCC  \n',body=two(' after 1','',glob=True))
row(1201,'external-plain-first','an EXTERNAL file of fixed format: one program without the phrase, the other BEFORE 1',[],want='AA  BB  \nCC  ',src=P+'; HRLHLHPDF409 (ED 2.1 en) forbids it not'+NOPAGE,body=two('',' before 1'))
row(1202,'external-plain-second','an EXTERNAL file of fixed format: one program AFTER 1, the other without the phrase',[],want='\nAA  BB  \nCC  \n',src=P+'; HRLHLHPDF409 (ED 2.1 en) forbids it not'+NOPAGE,body=two(' after 1',''))
row(1203,'external-lengths','an EXTERNAL file with records of 4 and 8 bytes: one program without the phrase, the other BEFORE 1',[],want='AA      BB  \nCC      ',src=P+NOPAGE,body=two('',' before 1',rec='01 r8 pic x(8).\n01 r pic x(4).').replace('open output f\n','open output f move spaces to r8\n'))
row(1206,'external-read','an EXTERNAL file: the program without the phrase also reads it: the file is written, and the run ends at OPEN INPUT; Java refuses the programs before the run',[],want='REFUSED',told='reading the EXTERNAL file F, which another program writes with ADVANCING',ways=('yes','yes','no'),args='--- not yet whether it is written with ADVANCING is not the same in all programs\n',src='ours: reading a file which is written with ADVANCING is not done yet; system-reference-2-54 (COBOL for UNIX 5.0): "records are not read as expected"',body=two('',' before 1').replace('close f display "00"','close f open input f display "00"'))
rows[-1][2]='the run ends at OPEN INPUT: reading the EXTERNAL file F, which another program writes with ADVANCING, file f.dat: AA  BB  \\nCC  '; cases[-1]+='--- file f.dat AA  BB  \\nCC  \n'
KEEP='as before: a new line for each plain record'
old3=lambda strip=False: old([((r.strip() if strip else r),p) for r,p in [(aa,None),(bb,(B,1)),(cc,None)]])
std=[(aa,None),(bb,(B,1)),(cc,None)]
MK='HRCDRHCDIR5H (ED 2.3 u1 ja); file.1 (COBOL 3.2) names what makes variable format; '+VAR
row(1204,'recmode-osvs','RECMODE"OSVS", records of 4 and 8: '+KEEP,[],want=old3(),defect=False,src=MK,body='$SET RECMODE"OSVS"\n'+prog(std,recs=R8))
row(1205,'recmode-rmcobol','RECMODE"RMCOBOL", RECORD CONTAINS 4 TO 8: '+KEEP,[],want=old3(),defect=False,src=MK,body='$SET RECMODE"RMCOBOL"\n'+prog(std,fd=' record contains 4 to 8',recs=R8))
nod=lambda b:b.replace('display s\n','')
row(1210,'dialect-entcobol','DIALECT"ENTCOBOL", which sets RECMODE"OSVS" and CHARSET"EBCDIC", one length: '+KEEP+', in ASCII',[],want=old3(),out='',defect=False,ways=('yes','yes','no'),args='--- not yet EBCDIC data\n',src=MK,body='$SET DIALECT"ENTCOBOL" SOURCEFORMAT"FREE"\n'+nod(prog(std)))
row(1211,'depending-alone','OCCURS DEPENDING ON without RECORDING MODE F: '+KEEP+', records of their own length',[],want='\nAABB\n\nCC\n',defect=False,src='file.1 (COBOL 3.2): the clause makes variable format with NOODOSLIDE; '+VAR,body=prog(std,recs='01 r. 05 c pic x occurs 1 to 8 depending on n.'))
row(1212,'depending-fixed','OCCURS DEPENDING ON with RECORDING MODE F, plain, BEFORE 1, plain: the plain records are the record area',[],want='AAxxxxxxBB\nCCxxxxxx',src='file.1 (COBOL 3.2): fixed format by RECORDING MODE F; '+P+NOPAGE,body=prog(std,fd=' recording mode f',recs='01 r. 05 c pic x occurs 1 to 8 depending on n.').replace('open output f\n','open output f move 8 to n move all "x" to r move 2 to n\n'))
def asg(n,name,sit,how,want,fname='f.dat',out='00',defect=True,args='',src=None,ways=('yes','yes','yes'),ws='',fd='',told=None):
    b=prog(std,fd=fd).replace('assign to "f.dat"',how).replace('01 n pic 9 value 2.','01 n pic 9 value 2.\n01 w pic x(9) value "f.dat".')
    row(n,name,sit,[],want=want,fname=fname,out=out,defect=defect,args=args,src=src,ways=ways,body=b,told=told)
W3=new(std,4); H='; how the file is named: HRLHLHPDF209 (VC 11.0 ja)'
asg(1213,'assign-item','ASSIGN TO an item','assign to w',W3,src=P+NOPAGE+H)
asg(1214,'assign-dynamic','ASSIGN TO DYNAMIC and an item','assign to dynamic w',W3,src=P+NOPAGE+H)
asg(1215,'assign-external','ASSIGN TO EXTERNAL and a word','assign to external fdat',W3,fname='FDAT',src=P+NOPAGE+H)
asg(1216,'assign-disk','ASSIGN TO DISK without a name','assign to disk',W3,fname='F',src=P+NOPAGE+H)
asg(1217,'assign-file-id','ASSIGN TO DISK and VALUE OF FILE-ID','assign to disk',W3,fd=' value of file-id is "f.dat"',src=P+NOPAGE+'; HRLHLHPDF40S (VC 11.0 ja)')
asg(1218,'assign-printer-1','ASSIGN TO PRINTER-1 without a name: LPT2 on UNIX, as before','assign to printer-1','\r\nAA\rBB\r\n\nCC\r',fname='LPT2',defect=False,src='HRLHLHPDFC0E (ED 2.1 en); prdevc (Server Express 4.0 SP2), 15.2.3')
asg(1219,'assign-lpt1','ASSIGN TO "LPT1", a file on UNIX: '+KEEP,'assign to "LPT1"',old3(),fname='LPT1',defect=False,src='ours: the name of a printer, on UNIX of a file (prdevc (Server Express 4.0 SP2), 15.2.3): no page tells whether it is a list device')
asg(1220,'assign-co','ASSIGN TO ":CO:", the standard output: '+KEEP,'assign to ":CO:"','',fname=None,out='\nAA  BB  \n\nCC  \n00',defect=False,src='ours: no page tells whether a device is a list device')
asg(1221,'assign-dev-stdout','ASSIGN TO "/dev/stdout": '+KEEP,'assign to "/dev/stdout"','',fname=None,out='\nAA  BB  \n\nCC  \n00',defect=False,src='ours: as FILES-1220')
asg(1222,'assign-pipe','ASSIGN TO a process, ">cat > f.dat": '+KEEP,'assign to ">cat > f.dat"',old3(),defect=False,src='BKFHFHNAMES012 (VC 2.3 U2 ja): the pipe; ours: no page tells whether it is a list device')
def sel2(first,second):
    b=HEAD%('','','','01 r pic x(4).'); b=b.replace(' file status is s.\n','.\nselect g assign to "f.dat".\n').replace('working-storage','fd g.\n01 q pic x(4).\nworking-storage')
    return b+first+second+'display "00" goback.\n'
FW='open %s f move "AA" to r write r move "BB" to r write r after 1 close f\n'; GW='open %s g move "CC" to q write q move "DD" to q write q close g\n'
row(1223,'two-selects-phrase-first','two SELECTs of one path: OUTPUT by the one with the phrase, EXTEND by the one without any: each by its own statements',[],want='AA  \nBB  \nCC  DD  ',body=sel2(FW%'output',GW%'extend'))
row(1224,'two-selects-plain-first','the other way round',[],want='CC  DD  AA  \nBB  \n',body=sel2(GW%'output',FW%'extend'))
V=' recording mode v'
def twof(p1,p2,f1,f2):
    b=two(p1,p2); i=b.index('end program M.'); return b[:i].replace('fd f external.','fd f external%s.'%f1)+b[i:].replace('fd f external.','fd f external%s.'%f2)
PT='writing without ADVANCING to the EXTERNAL file F, which another program writes with ADVANCING (UFI052'
for n,(nm,sit,p1,p2,f1,f2,w) in enumerate([('v-phrase-first','the first program of RECORDING MODE V with AFTER 1, the second of fixed format without the phrase',' after 1','',V,'','\nAA  \n'),('v-plain-second','the first of fixed format with AFTER 1, the second of RECORDING MODE V without the phrase',' after 1','','',V,'\nAA  \n'),('v-phrase-second','the first of fixed format without the phrase, the second of RECORDING MODE V with AFTER 1','',' after 1','',V,''),('v-plain-first','the first of RECORDING MODE V without the phrase, the second of fixed format with AFTER 1','',' after 1',V,'','')]):
    row(1225+n,'external-'+nm,'an EXTERNAL file: '+sit+': the point UFI052, as before',[],want='REFUSED',told=PT,defect=False,src=VAR+'; HRLHLHPDF409 (ED 2.1 en)',body=twof(p1,p2,f1,f2))
row(1229,'external-device','an EXTERNAL file on ":CO:", both of fixed format, one with the phrase: the point UFI052, as before',[],want='REFUSED',told=PT,defect=False,src='ours: as FILES-1220; HRLHLHPDF409 (ED 2.1 en)',body=two('',' before 1').replace('"f.dat"','":CO:"'))
NAR='ours: the narrow rule: only with RECMODE"F" is there no doubt; HRCDRHCDIR5H (ED 2.3 u1 ja) calls a file with records of one length fixed with "OSVS" too'
row(1230,'recmode-osvs-one','RECMODE"OSVS", one length, in ASCII: '+KEEP,[],want=old3(),defect=False,src=NAR,body='$SET RECMODE"OSVS"\n'+prog(std))
row(1231,'assign-dev-redirected','ASSIGN TO "/dev/stdout", the output of the run redirected to a file, and to a pipe: the same bytes as FILES-1221',[],want='',fname=None,out='\nAA  BB  \n\nCC  ',defect=False,src='ours: a name below /dev/ is a device, whatever is behind it',body=nod(prog(std)).replace('assign to "f.dat"','assign to "/dev/stdout"'))
asg(1232,'assign-lpt1-mapped','ASSIGN TO "LPT1" with dd_LPT1=rep.txt: '+KEEP,'assign to "LPT1"',old3(),fname='rep.txt',defect=False,args='--- env dd_LPT1 rep.txt\n',src='ours: as FILES-1219; one of the two names is that of a printer')
asg(1233,'assign-mapped-to-lpt1','ASSIGN TO "REP" with dd_REP=LPT1: '+KEEP,'assign to "REP"',old3(),fname='LPT1',defect=False,args='--- env dd_REP LPT1\n',src='ours: as FILES-1219; one of the two names is that of a printer')
row(1207,'gc-plain','GnuCOBOL: plain, AFTER 1, plain, as before, the record alone',[],want='AA  \nBB  CC  \n',defect=False,dialect='GC',src='measured: crates/cobaltite-interp/tests/gnucobol.rs (cobc 3.2)',body=prog([(aa,None),(bb,(A,1)),(cc,None)]))
row(1208,'ibm-plain','IBM: plain, AFTER 1, plain: the plain record is AFTER 1, as before',[],want='\nAA  \nBB  \nCC  \n',defect=False,dialect='IBM',src='Enterprise COBOL 6.4 Language Reference, PDF page 502: "as if AFTER ADVANCING 1 LINE"',body=prog([(aa,None),(bb,(A,1)),(cc,None)]).replace('"f.dat"','F'))
row(1209,'line-sequential','LINE SEQUENTIAL: plain, BEFORE 1, plain: one end of a line each, as before',[],want='AA\nBB\nCC\n',defect=False,src='HRLHLHPDFC0E (ED 2.1 en)',body=prog([(aa,None),(bb,(B,1)),(cc,None)],org=' organization line sequential'))
for r in rows:
    if 'file ' not in r[2]: r[2]=r[2].rstrip()
for r in rows: r[2]=re.sub(r'file (\S+): (.*)$',r'file \1: "\2"',r[2])
if __name__=='__main__':
    T=WT+'design/cases/files.tsv'; s=[l for l in open(T,encoding='utf8').read().rstrip('\n').split('\n') if not re.match(r'FILES-(11[7-9]\d|12[0-3]\d)\t',l)]
    for i,l in enumerate(s):
        c=l.split('\t')
        if c[0]=='FILES-422': c[1]='MF: as FILES-420, a file of RECORDING MODE V'; c[3]='HRLHLHPDFC0E, HRLHLHPDF409 (ED 2.1 en): no page forbids it, none tells what is written in variable format'
        if c[0]=='FILES-424': c[1]='MF: as FILES-420, a file of RECORDING MODE V, UFI052 unguaranteed'; c[2]='written as AFTER ADVANCING 1 LINE, with a warning; Java not yet'; c[3]='ours: UFI052, which no page settles'; c[6]='no'; c[7]='apps/cobaltite-cli/tests/compile.rs::compiled_programs_do_what_run_does[external-advancing-level-mf.cbl]'
        s[i]='\t'.join(c)
    cols=len(s[0].split('\t'))
    open(T,'w',encoding='utf8').write('\n'.join(s+['\t'.join(r+['']*(cols-len(r))) for r in rows])+'\n')
    open(L+'T1217-programs.txt','w').write('\n'.join(cases)); print(len(rows),cols)
