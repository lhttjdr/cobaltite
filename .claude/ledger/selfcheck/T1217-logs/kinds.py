# kinds.py: 16 kinds of file x 5 orders, each run today with run, compiled and Java: kinds.tsv. Redirected and renamed names too.
import subprocess,os,shutil,re,sys
from concurrent.futures import ThreadPoolExecutor
B=os.path.dirname(os.path.abspath(__file__))+'/'; sys.path.insert(0,B); import make
from make import A,B as BE,aa,bb,cc
R='/home/demo/Workspaces/koopa-rs/'; C=R+'target/debug/cobaltite'
ORD={'plain, BEFORE 1, plain':([(aa,None),(bb,(BE,1)),(cc,None)],''),'plain, AFTER 1, plain':([(aa,None),(bb,(A,1)),(cc,None)],''),'plain, AFTER PAGE, plain':([(aa,None),(bb,(A,'P')),(cc,None)],''),'AFTER 1, plain':([(aa,(A,1)),(bb,None)],''),'plain, plain; phrase never reached':([(aa,None),(bb,None)],'if k = 9 write r after 1 end-if\n')}
ODO='01 r. 05 c pic x occurs 1 to 8 depending on n.'
def asg(how): return lambda b:b.replace('assign to "f.dat"',how).replace('01 n pic 9 value 2.','01 n pic 9 value 2.\n01 w pic x(9) value "f.dat".')
I=lambda b:b
fill=lambda b:b.replace('open output f\n','open output f move 8 to n move all "x" to r move 2 to n\n')
# name: (first columns, change of the program, keywords, line before, file, row)
K={'item':('item','ASSIGN: item',asg('assign to w'),{},'','f.dat',1213),'dynamic':('DYNAMIC item','ASSIGN: DYNAMIC',asg('assign to dynamic w'),{},'','f.dat',1214),'external':('EXTERNAL word','ASSIGN: EXTERNAL',asg('assign to external fdat'),{},'','FDAT',1215),'disk':('DISK','ASSIGN: DISK without a name',asg('assign to disk'),{},'','F',1216),'fileid':('DISK','ASSIGN: VALUE OF FILE-ID',asg('assign to disk'),dict(fd=' value of file-id is "f.dat"'),'','f.dat',1217),
'odof':('literal','OCCURS DEPENDING ON, RECORDING MODE F',fill,dict(fd=' recording mode f',recs=ODO),'','f.dat',1212),
'printer1':('PRINTER-1','ASSIGN: PRINTER-1 without a name',asg('assign to printer-1'),{},'','LPT2',1218),'lpt1':('"LPT1"','ASSIGN: name of a printer, UNIX',asg('assign to "LPT1"'),{},'','LPT1',1219),'co':('":CO:"','ASSIGN: standard output',asg('assign to ":CO:"'),{},'','-',1220),'dev':('"/dev/stdout"','ASSIGN: special file',asg('assign to "/dev/stdout"'),{},'','-',1221),'pipe':('">cat > f.dat"','ASSIGN: process',asg('assign to ">cat > f.dat"'),{},'','f.dat',1222),
'osvs':('literal','RECMODE: "OSVS", 4 and 8',I,dict(recs=make.R8),'$SET RECMODE"OSVS"\n','f.dat',1204),'osvs1':('literal','RECMODE: "OSVS", one length',I,{},'$SET RECMODE"OSVS"\n','f.dat',1230),'rm':('literal','RECMODE: "RMCOBOL", 4 TO 8',I,dict(fd=' record contains 4 to 8',recs=make.R8),'$SET RECMODE"RMCOBOL"\n','f.dat',1205),
'ent':('literal','RECMODE: by DIALECT"ENTCOBOL", ENTCOBOL, one length, EBCDIC',lambda b:b.replace('display s\n',''),{},'$SET DIALECT"ENTCOBOL" SOURCEFORMAT"FREE"\n','f.dat',1210),'odo':('literal','OCCURS DEPENDING ON, no RECORDING MODE',I,dict(recs=ODO),'','f.dat',1211),'ebcdic':('literal','CHARSET"EBCDIC", fixed',I,{},'$SET CHARSET"EBCDIC"\n','f.dat',1197)}
def run(d,o,fname,env=None,redirect=False,ways=(0,1,2)):
    e={**os.environ,**(env or {})}
    def got(out):
        if redirect: out=open(d+'/red','rb').read() if os.path.exists(d+'/red') else b''; os.path.exists(d+'/red') and os.remove(d+'/red'); return make.esc(out.decode('latin-1'))
        if fname=='-': return make.esc(out.decode('latin-1'))
        p=d+'/'+fname
        if not os.path.exists(p): return 'none'
        b=open(p,'rb').read(); os.remove(p); return make.esc(b.decode('latin-1'))
    def r(a):
        if redirect:
            with open(d+'/red','wb') as f: x=subprocess.run(a,cwd=d,stdin=subprocess.DEVNULL,stdout=f,stderr=subprocess.PIPE,env=e); return x.returncode,b'',x.stderr
        x=subprocess.run(a,cwd=d,stdin=subprocess.DEVNULL,capture_output=True,env=e); return x.returncode,x.stdout,x.stderr
    c,out,err=r([C,'run',*o,'m.cbl']); L=[got(out) if c==0 else 'refused: '+err.decode('latin-1')[-90:].replace('\n',' ')]
    x=subprocess.run([C,'compile',*o,'m.cbl','-o','x'],cwd=d,capture_output=True)
    if x.returncode==0: c,out,_=r(['./x']); L.append(got(out)); os.remove(d+'/x')
    else: L.append('refused')
    if redirect: return L
    x=subprocess.run([R+'tools/dev/try.sh','m.cbl',*o],cwd=d,capture_output=True,env=e); t=x.stdout
    if b'java refuses' in t:
        L.append('refused'); fname!='-' and os.path.exists(d+'/'+fname) and os.remove(d+'/'+fname)
    elif fname=='-': L.append(make.esc(t.split(b'== java\n',1)[1].split(b'-- status')[0].decode('latin-1')))
    else: L.append(got(b''))
    return L
O=['--format','FREE','--dialect','MF','--rules',B+'../c/ux.toml']
def one(j):
    k,o=j; a,f,ch,kw,pre,fn,row=K[k]; ops,extra=ORD[o]; d=B+'k/%s-%d'%(k,list(ORD).index(o)); shutil.rmtree(d,ignore_errors=True); os.makedirs(d)
    open(d+'/m.cbl','w').write(pre+ch(make.prog(ops,extra=extra,**kw))); return [k,o]+run(d,O,fn)
if __name__=='__main__':
    with ThreadPoolExecutor(3) as e: L=list(e.map(one,[(k,o) for k in K for o in ORD]))
    open(B+'kinds.tsv','w').write('\n'.join('\t'.join(l) for l in L)+'\n'); print(len(L))
