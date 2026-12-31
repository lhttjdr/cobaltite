from lib import prog
P=[]  # row, label, dialect, args, source, expected plain writes told: list of texts of lines or [] ; 'both' = both plain ones
def c(row,label,exp,dialect='MF',args=(),**k): P.append((row,label,dialect,tuple(args),prog(**k),exp))
D='"o.dat"'; X=['AA','CC']
two=lambda a,b='':f'open output f\nmove "AA" to r write r {a}\nmove "BB" to r write r {b}\nclose f\n'
for o in ('','organization sequential','organization record sequential','organization binary sequential'): c(1360,'org '+o,X,select=f'{D} {o}'.strip())
for a in ('after page','before page','after 0','before 0','before 2 lines','after n','after top-of-form','before advancing 1 line'):
    c(1360,'phrase '+a,['AA'],select=D,body=two('',a),special='configuration section.\nspecial-names. c01 is top-of-form.\n')
    c(1360,'phrase first '+a,['BB'],select=D,body=two(a),special='configuration section.\nspecial-names. c01 is top-of-form.\n')
c(1361,'phrase never reached',['AA','BB'],select=D,body=two('')+'stop run.\nnever.\nwrite r after 1.\n')
c(1361,'plain in a loop with test after',['AA'],select=D,body='open output f\nperform with test after until n = 2\nmove "AA" to r write r from r-after\nend-perform\nwrite r after 1\nclose f\n')
c(1362,'only plain, FROM R-AFTER',[],select=D,body=two('').replace('write r','write r from r-after'))
c(1362,'all with the phrase',[],select=D,body=two('after page','after 1'))
c(1362,'plain G, phrase F',[],select=D+'.\nselect g assign to "g.dat"',recs='01 r pic x(4).\nfd g.\n01 r2 pic x(4).',body='open output f g\nwrite r after 1\nmove "AA" to r2 write r2\nclose f g\n')
LS='organization line sequential'
c(1363,'line sequential',[],select=f'{D} {LS}')
for d,name in (('$set sequential"line"','seqline'),('$set rm','rm'),('$set rm"ansi"','rmansi')):
    for o in ('','organization sequential','organization record sequential','organization binary sequential'):
        L=('binary' in o) if name=='rmansi' else not('record' in o or 'binary' in o)
        c(1363 if L else 1364,f'{name} {o}',[] if L else X,select=f'{D} {o}'.strip(),head=d)
for a in ('printer "o.dat"','printer-1 "o.dat"','printer','line advancing file "o.dat"','external line advancing file odat'): c(1365,a,[],select=a)
for o in ('','organization sequential','organization record sequential','organization binary sequential'):
    c(1365 if 'record' not in o and 'binary' not in o else 1364,'seqadv '+o,X if 'record' in o or 'binary' in o else [],select=f'{D} {o}'.strip(),head='$set sequential"advancing"',args=('--unspecified','UFI054=unguaranteed') if 'binary' in o else ())
c(1366,'linage',[],select=D,fd='linage is 10')
for fd in ('recording mode v','record is varying in size from 2 to 4 characters'): c(1367,fd,[],select=D,fd=fd,recs='01 r pic x(4). 01 r2 pic x(2).')
ODO='01 r. 02 r1 pic x(2). 02 g. 03 t pic x occurs 1 to 4 depending on n.'
c(1367,'odo below a group',[],select=D,recs=ODO)
c(1367,'odo in the second record',[],select=D,recs='01 r pic x(4).\n'+ODO.replace('01 r.','01 r2.'))
c(1368,'recording mode f, odo',X,select=D,fd='recording mode f',recs=ODO)
c(1368,'record contains 2 to 4',X,select=D,fd='record contains 2 to 4')
c(1368,'recording mode f',X,select=D,fd='recording mode f')
c(1368,'two lengths',X,select=D,recs='01 r pic x(4). 01 r2 pic x(8).')
for m in ('v','osvs','rmcobol'): c(1369,'recmode '+m,[],select=D,head=f'$set recmode"{m}"')
c(1369,'recmode f',X,select=D,head='$set recmode"f"')
c(1369,'charset ebcdic',[],select=D,head='$set charset"ebcdic"')
c(1369,'dialect entcobol',[],select=D,head='$set dialect"entcobol" sourceformat"free"')
for v in ('MF','MF:COBOL-3.2','MF:NE-5.1','MF:VC-2.3-U2'):
    c(1370,v+' keyboard',X,dialect=v,select='keyboard "o.dat"')
for v in ('MF:OC-4.1','MF:SX-2.0','MF:SX-4.0-SP2','MF:SX-5.0'):
    c(1370,v+' display',[],dialect=v,args=('--unspecified','UFI029=unguaranteed'),select='display "o.dat"')
    c(1370,v+' plain name',X,dialect=v,select=D)
for n in ('/dev/stdout','//dev/stdout','/tmp/../dev/stdout','LPT1','lpt2','sub/LPT1',':CO:','stdout','stderr','>cat','|cat','<cat','CON','nul','COM1','LPT3','stdout '): c(1371,'name '+n,[],select=f'"{n}"')
c(1372,'external lpt1',[],select='external lpt1')
c(1372,'external x-lpt1',[],select='external x-lpt1')
c(1372,'file-id lpt1',[],select=D,fd='value of file-id "LPT1"')
c(1372,'disk, file-id /dev/stdout',[],select='disk',fd='value of file-id "/dev/stdout"')
c(1372,'disk, file named lpt1',[],select='disk',f='lpt1')
for n in ('LPT1.txt','/device/a','dev/a','/tmp/dev/a','xstdout','COM','/dev/../home/demo/tmp/T1298-d/esc'): c(1373,'name '+n,X,select=f'"{n}"')
c(1373,'file-id o.dat over LPT1',X,select='"LPT1"',fd='value of file-id "o.dat"')
for a in ('w','dynamic w','disk "o.dat"','disk','file "o.dat"','external odat'): c(1373,'assign '+a,X,select=a)
def nest(outer,inner,fd='global',own=''):
    return prog(select=D,fd=fd,body=f'open output f\n{outer}\ncall "u"\nclose f\n',tail=f'stop run.\nidentification division.\nprogram-id. u.\n{own}procedure division.\n{inner}\nend program u.\nend program t.')
OWN='environment division.\ninput-output section.\nfile-control.\nselect f assign to "i.dat".\ndata division.\nfile section.\nfd f.\n01 r pic x(4).\n'
for lab,o,i,e,own in (('plain outside','move "AA" to r write r','write r after 1.',['AA'],''),('plain inside','write r after 1','move "AA" to r write r.',['AA'],''),
                      ('own file of the inner program','move "AA" to r write r','write r after 1.',[],OWN)):
    P.append((1374,'global, '+lab,'MF',(),nest(o,i,own=own),e))
c(1374,'R OF F beside R OF G',['AA'],select=D+'.\nselect g assign to "g.dat"',recs='01 r pic x(4).\nfd g.\n01 r pic x(4).',body='open output f g\nmove "AA" to r of f write r of f\nwrite r of f after 1\nmove "GG" to r of g write r of g\nclose f g\n')
def ext(fd2='external',f2='f',lab2='"o.dat"',b1='move "AA" to r write r',b2='write r after 1'):
    a=prog(select=D,fd='external',body=f'open output f\n{b1}\ncall "u"\nclose f\n',tail='stop run.\nend program t.')
    b=prog(select=lab2,fd=fd2,name='u',f=f2,body=b2,tail='goback.\nend program u.')
    return a+b
P.append((1375,'external, plain first','MF',(),ext(),['AA']))
P.append((1375,'external, phrase first','MF',(),ext(b1='write r after 1',b2='move "AA" to r write r'),['AA']))
P.append((1375,'external, other case','MF',(),ext(f2='F'),['AA']))
P.append((1375,'external, mode v','MF',(),ext(fd2='external recording mode v'),[]))
P.append((1375,'not external in the other','MF',(),ext(fd2=''),[]))
for d in ('GC','IBM','ISO:1985','RM'): c(1376,'dialect '+d,[],dialect=d,select=D)
c(1376,'DIALECT RM',[],select=f'{D} organization record sequential',head='$set dialect"rm"')
c(1377,'tab',X,select=D,body='open output f\nmove "AA" to r write r\nmove "BB" to r write r after tab\nmove "CC" to r write r\nclose f\n')
c(1377,'formfeed',X,select=D,body='open output f\nmove "AA" to r write r\nmove "BB" to r write r after formfeed\nmove "CC" to r write r\nclose f\n')
# the remedies as the message says them: nothing is told any more
c(1378,'remedy: all AFTER',[],select=D,body=two('after advancing 1 line','after page'))
c(1378,'remedy: all BEFORE',[],select=D,body=two('before advancing 1 line','before 1'))
c(1378,'remedy: LINE ADVANCING FILE before a literal',[],select='line advancing file "o.dat"')
c(1378,'remedy: LINE ADVANCING FILE before an item',[],select='line advancing file w')
c(1378,'remedy: LINE ADVANCING FILE after DYNAMIC',[],select='dynamic line advancing file w')
c(1378,'remedy: LINE ADVANCING FILE after EXTERNAL',[],select='external line advancing file odat')
for v,e in (('MF:OC-4.1',X),('MF:SX-2.0',[]),('MF:VC-2.1',[]),('MF:COBOL-3.2',X)): c(1373 if e else 1371,v+' name >rep',e,dialect=v,select='">rep"')
c(1373,'MF:LEVEL-10 name >rep',X,dialect='MF:LEVEL-10',select='">rep"')
c(1361,'plain in END-OF-PAGE of another file',['CC'],select=D+'.\nselect g assign to "g.dat"',fd='',recs='01 r pic x(4).\nfd g linage is 2.\n01 r2 pic x(4).',body='open output f g\nwrite r2\nwrite r2 at end-of-page\nmove "CC" to r write r\nend-write\nwrite r after 1\nclose f g\n')
c(1366,'report',[],select=D+'.\nselect g assign to "g.dat"',fd='report is rr',recs='',body='open output f g\nwrite r after 1\nclose f g\n') if False else None
_r=prog(select='"o.dat"',fd='report is rr').replace('working-storage section.','report section.\nrd rr.\n01 d type detail line plus 1. 02 column 1 pic x value "x".\nworking-storage section.') 
_r=_r.replace('report section.','XX',1).replace('working-storage section.','WW',1) if False else _r
P.append((1366,'report','MF',(),_r,[]))

c(1373,'assign disk from w',X,select='disk from w')
c(1378,'remedy: DISK FROM, all AFTER',[],select='disk from w',body=two('after advancing 1 line','after page'))
FS='environment division.\ninput-output section.\nfile-control.\nselect g assign to "g.dat".\ndata division.\nfile section.\nfd g.\n01 r pic x(4).\n'
def cls(a,b): return ('identification division.\nprogram-id. t.\nenvironment division.\nclass-control.\nC is class "c".\ndata division.\nworking-storage section.\n01 o object reference.\n'
 'procedure division.\ninvoke C "new" returning o\ninvoke o "m1"\nstop run.\nend program t.\nclass-id. C inherits from base.\nenvironment division.\nclass-control.\nbase is class "base"\nC is class "c".\n'
 'object.\nmethod-id. "m1".\n'+FS+f'procedure division.\nopen output g\nmove "AA" to r write r {a}\nmove "BB" to r write r {b}\nclose g\nexit method.\nend method "m1".\nend object.\nend class C.\n')
P.append((1374,'a file in a method of a class','MF',(),cls('','after 1'),['AA']))
P.append((1374,'a file in a method, all with the phrase','MF',(),cls('after 1','after 1'),[]))
