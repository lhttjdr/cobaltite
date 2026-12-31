import sys,re,json
from concurrent.futures import ThreadPoolExecutor
from lib import *
import lib
from model import told
from cases import P
bad=0
import tempfile
def plain(src): return re.sub(r'(write r(?:2| of \w)?(?: from \S+)?) (?:after|before)(?: advancing)?(?: page| top-of-form| tab| formfeed| \d(?: lines?)?| n\b)?',r'\1',src)
def one(a):
    i,(row,lab,d,args,src,exp)=a
    w=f'/home/demo/tmp/T1298-d/w{i}'; shutil.rmtree(w,ignore_errors=True); os.makedirs(w)
    def r(cmd,s,extra=()):
        for f in os.listdir(w): os.remove(f'{w}/{f}') if os.path.isfile(f'{w}/{f}') else None
        open(w+'/p.cbl','w').write(s)
        p=subprocess.run([B,cmd,'--dialect',d]+(['--rules',RULES] if d.startswith('MF') else [])+[*args,*extra,'--format','free','p.cbl'],cwd=w,capture_output=True,timeout=300,stdin=subprocess.DEVNULL)
        return p, {f:open(f'{w}/{f}','rb').read() for f in os.listdir(w) if f!='p.cbl' and os.path.isfile(f'{w}/{f}')}
    ck,_=r('check',src); li,_=r('lint',src); rn,f1=r('run',src); pl,f2=r('run',plain(src))
    shutil.rmtree(w,ignore_errors=True)
    lines=src.split('\n'); m=told(src,d)
    want=[k for k,l in enumerate(lines,1) if any(f'"{e}"' in l and 'write r' in l and 'procedure' not in l for e in exp)]
    e=lambda p:[x[:150] for x in (p.stderr+p.stdout).decode('utf8','replace').splitlines() if 'only assumed' not in x][:1]
    ids=lambda p:sorted(set(re.findall(r'\[([A-Z]{3}\d{3})\]',(p.stdout+p.stderr).decode('utf8','replace'))))
    ok=m==want
    data=next(iter(f2.values()),pl.stdout) if pl.returncode==0 else None
    fixed=data is not None and data!=b'' and b'\n' not in data and b'\r' not in data
    kind='fixed' if fixed else 'other' if data else 'none'
    if m and kind=='other': ok=False
    lab=f'{lab} [{kind}]'
    return ok,f'{"ok " if ok else "BAD"}\tFILES-{row}\t{lab}\t{d}\tmodel {m}\twant {want}\tcheck {ck.returncode} {ids(ck)}\tlint {li.returncode} {ids(li)}\trun {rn.returncode} {f1 or rn.stdout[:60]} {e(rn) if rn.returncode else ""}\tall plain {pl.returncode} {f2 or pl.stdout[:60]} {e(pl) if pl.returncode else ""}'
with ThreadPoolExecutor(3) as ex:
    for ok,l in ex.map(one,enumerate(P)): bad+=not ok; print(l,flush=True)
print(len(P),'programs,',bad,'against the rows')
