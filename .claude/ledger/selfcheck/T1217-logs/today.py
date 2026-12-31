# today.py: each program today with run, compiled and Java; and with the rule same-line: today.tsv
import subprocess,os,shutil,re,sys
from concurrent.futures import ThreadPoolExecutor
B=os.path.dirname(os.path.abspath(__file__))+'/'; sys.path.insert(0,B); import make
R='/home/demo/Workspaces/koopa-rs/'; C=R+'target/debug/cobaltite'
def un(b): return make.esc(b.decode('latin-1')) if b is not None else '-'
def fil(d):
    for n in('f.dat','F','f','FDAT','LPT1','LPT2','rep.txt'):
        p=d+'/'+n
        if os.path.exists(p): b=open(p,'rb').read(); os.remove(p); return un(b[128:] if b[:2]==b'0~' else b)
    return '-'
IDS=set(sys.argv[1:])
def one(c):
    i=c.split()[1]; body=c.split('--- source\n')[1].split('--- out\n')[0]; dia=re.search(r'dialect (\S+)',c)[1]; d=B+'w/'+i; shutil.rmtree(d,ignore_errors=True); os.makedirs(d); open(d+'/m.cbl','w').write(body)
    o=['--format','FREE','--dialect',dia]+(['--rules',B+'../c/ux.toml'] if dia=='MF' else [])+(['--unspecified','UFI052=unguaranteed'] if 'unguaranteed UFI052' in c else []); out=[i]
    e={**os.environ,**dict(re.findall(r'--- env (\S+) (\S+)',c))}
    def r(a):
        x=subprocess.run(a,cwd=d,stdin=subprocess.DEVNULL,capture_output=True,env=e); t=(x.stdout+b'~'+x.stderr).decode('latin-1'); return x.returncode,'|'.join(l for l in t.split('\n') if l and not l.startswith('What the'))
    c1,t=r([C,'run']+o+['m.cbl']); out+=[fil(d),re.sub(r'/home/\S*/','',t)[:150]]
    c2,t2=r([C,'compile']+o+['m.cbl','-o','x']); 
    if c2==0: r(['./x']); out.append(fil(d)); os.remove(d+'/x')
    else: out.append('refused')
    c3,t3=r([R+'tools/dev/try.sh','m.cbl']+o); f=fil(d); out.append('refused' if 'java refuses' in t3 else f)
    return out
with ThreadPoolExecutor(3) as e: L=list(e.map(one,[c for c in make.cases if not IDS or c.split()[1][6:] in IDS]))
open(B+('today.tsv' if not IDS else 'part.tsv'),'w').write('\n'.join('\t'.join(l) for l in L)+'\n')
W={r[0]:r for r in make.rows}
for l in L:
    w=W[l[0]]; m=re.search(r'file \S+: "(.*)"$',w[2]); want=m[1] if m else '?'
    ok=l[1]==want; print(l[0],w[8],'RIGHT' if ok else 'other','| today',l[1],'| C','=' if l[3]==l[1] else l[3],'| J','=' if l[4]==l[1] else l[4],'| shall',want,'|',l[2][:110])
