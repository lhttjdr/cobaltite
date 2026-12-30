import re,os,subprocess,sys,json,struct
from concurrent.futures import ThreadPoolExecutor
exec(open(os.path.expanduser('~/.cobaltite/scratch-moved/T1253/m.py')).read().split("P={}")[0]); os.environ['TERM']='dumb'
def run(a,**k):
    try: r=subprocess.run(a,capture_output=True,text=True,timeout=60,errors='replace',stdin=subprocess.DEVNULL); return r.returncode,r.stdout,r.stderr
    except subprocess.TimeoutExpired: return 'timeout','',''
COBC=os.path.expanduser('~/.local/share/mise/installs/nix-gnucobol/latest/bin/cobc')
R={}
for w in ('comp-5','comp','comp-4','binary','comp-x'):
    for p in ('9(2)','9(4)','9(9)','9(18)','s9(4)','s9(9)','s9(18)','9(4)v99','s9(9)v99','9(9)pp'): R[f'{p} {w}']=f'pic {p} {w}'
for w in ('binary-char','binary-short','binary-long','binary-double'):
    R[w+' unsigned']=w+' unsigned'; R[w]=w
R['index']='usage index'
for w in ('','comp-3','comp-6'):
    for p in ('9(9)','9(10)','9(12)','s9(9)','s9(18)','9(9)v99','s9(9)v99','9(4)'):
        if w=='comp-6' and p[0]=='s': continue
        R[f'{p} {w}'.strip()]=f'pic {p} {w}'
R['comp-1']='comp-1'; R['comp-2']='comp-2'
STD=('default','mf','ibm','mvs','realia','acu','rm','bs2000','gcos','xopen')
OP={'7':'7','D4':'D4','DS':'DS','DU7':'DU7','DU1':'DU1','DUB':'DUB','CUB':'CUB','DL7':'DL7','D4 0':'D4 0','0 D4':'0 D4','D4 zero':'D4 zero','length':"function length ('abcdefg')",'byte-length':"function byte-length ('abcdefg')",'byte-length item':'function byte-length (X7)','length of':'length of X7','max':"function max (D4 1)",'2147483648':'2147483648','4 3':'4 3','D4 DS':'D4 DS'}
PH={'':'','not':" not on size error continue",'on':" on size error continue",'rounded':'R'}
def stmts():
    for v in ('subtract','add'):
        for o,t in OP.items():
            for ph,pt in PH.items():
                yield (v,o,ph),f"{v} {t} {'from' if v=='subtract' else 'to'} N{' rounded' if pt=='R' else pt}"+(f" end-{v}" if pt and pt!='R' else '')
    yield ('set down','D4',''),"set N down by D4"
    yield ('set up','DS',''),"set N up by DS"
    yield ('varying','-7',''),"perform varying N from 5 by -7 until N not = 5 continue end-perform"
    yield ('varying','DS',''),"perform varying N from 5 by DS until N not = 5 continue end-perform"
    yield ('corr sub','D4',''),"subtract corresponding GD from G"
    yield ('corr add','DS',''),"add corresponding GS to G"
    yield ('compute','D4',''),"compute N = N - D4"
    yield ('giving','D4',''),"subtract D4 from N giving N"
def prog(decl,only=None):
    b=[]
    for i,(k,s) in enumerate(stmts()):
        if only is not None and i not in only: continue
        b.append(f"{'move 5 to N' if 'index' not in decl else 'set N to 5'}\n{s}\ndisplay '{i}:' function hex-of (G)")
    return f"identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 G.\n 05 N {decl}.\n01 GD.\n 05 N pic 9(4) value 7.\n01 GS.\n 05 N pic s9(4) value -7.\n01 D4 pic 9(4) value 7.\n01 DS pic s9(4) value -7.\n01 DU7 pic 9(9) comp-5 value 7.\n01 DU1 pic 9(9) comp-5 value 1.\n01 DUB pic 9(9) comp-5.\n01 DUR redefines DUB pic x(4).\n01 CUB pic 9(9) comp.\n01 CUR redefines CUB pic x(4).\n01 DL7 pic 9(10) value 7.\n01 X7 pic x(7).\nprocedure division.\nmove x'00286BEE' to DUR move x'EE6B2800' to CUR.\n".replace(' N ',' N ').replace("from N","from N")+'\n'.join(b).replace(' N',' N OF G').replace('function hex-of (G)','function hex-of (G)')+"\nstop run.\n"
def one(a):
    r,std=a; decl=R[r]; keys=list(stmts()); live=set(range(len(keys))); n=re.sub(r'\W','_',r+'_'+std); out={}
    for _ in range(12):
        open(n+'.cbl','w').write(prog(decl,live)); c,o,e=run([COBC,'-x','-free','-w','-std='+std,'-o',n+'.exe',n+'.cbl'])
        if not c: break
        src=open(n+'.cbl').read().split('\n'); bad=set()
        for m in re.finditer(r'cbl:(\d+): error',e):
            l=int(m[1])
            for q in range(l-1,min(len(src),l+3)):
                k=re.match(r"display '(\d+):'",src[q])
                if k: bad.add(int(k[1])); break
        if not bad: out={'all':'REF '+e[:120]}; live=set(); break
        live-=bad
        for i in bad: out[i]='REF'
    if live and not c:
        x=run(['./'+n+'.exe'])
        for l in x[1].split('\n'):
            m_=re.match(r'^(\d+):([0-9A-F]+)$',l.strip())
            if m_: out[int(m_[1])]=m_[2]
            elif l.strip(): out.setdefault('odd',[]).append(l)
        if x[0]: out['end']=str(x[0])+x[2][:80]
    for q in ('.exe',): 
        if os.path.exists(n+q): os.remove(n+q)
    return r,std,out
def mine(a):
    r,rs=a; keys=list(stmts()); live=set(range(len(keys))); n='o'+re.sub(r'\W','_',r+'_'+rs); out={}
    for _ in range(4):
        open(n+'.cbl','w').write(prog(R[r],live)); c,o,e=run([OURS,'run','--rules',rs,'--format','FREE',n+'.cbl'])
        src=open(n+'.cbl').read().split('\n'); bad=set()
        if c==0: break
        for m in re.finditer(r'cbl:(\d+):\d+: ',e):
            for q in range(int(m[1])-1,min(len(src),int(m[1])+3)):
                k=re.match(r"display '(\d+):'",src[q])
                if k: bad.add(int(k[1])); break
        if not bad: out={'all':'REF '+e[:120]}; break
        live-=bad
        for i in bad: out[i]='REF'
    for l in o.split('\n'):
        m_=re.match(r'^(\d+):([0-9A-F]+)$',l.strip())
        if m_: out[int(m_[1])]=m_[2]
    return r,rs,out
if __name__=='__main__':
    J=[(r,s) for r in R for s in STD]
    with ThreadPoolExecutor(4) as ex: C=list(ex.map(one,J))
    json.dump(C,open('cobc.json','w'))
    J=[(r,s) for r in R for s in ('GC','GC,GC+MF','GC,GC+IBM','GC,GC+MVS','GC,GC+ACU','GC,GC+RM')]
    with ThreadPoolExecutor(4) as ex: O=list(ex.map(mine,J))
    json.dump(O,open('ours.json','w')); print('done',len(C),len(O))
