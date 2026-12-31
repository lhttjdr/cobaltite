import sys,re,json
from concurrent.futures import ThreadPoolExecutor
from lib import *
import lib
from model import told,offers,programs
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
    ck,_=r('check',src); note=''
    if args:   # lint takes no --unspecified: the level comes from [unspecified] of a project; and once at refuse, the default
        code=args[1].split('=')[0]; rcs=[]
        for level in ('refuse','unguaranteed'):
            open(w+'/p.cbl','w').write(src)
            open(w+'/cobaltite.toml','w').write(f'[project]\nsources = ["."]\n\n[source]\ndialect = "{"mf" if d=="MF" else d}"\nformat = "free"\nrules = ["{RULES}"]\n\n[unspecified]\nrules = {{ {code} = "{level}" }}\n')
            li=subprocess.run([B,'lint','--project','.','p.cbl'],cwd=w,capture_output=True); rcs.append(f'lint {li.returncode} at {level}')
            pc=subprocess.run([B,'check','--json','--for','run','--project','.','p.cbl'],cwd=w,capture_output=True); rcs.append(f'check --for run {pc.returncode}, names {sorted(set(re.findall(chr(85)+r"FI0[0-9]+",pc.stdout.decode())))}')
        note=f' by [unspecified] of a project: {rcs}'
        if any(' 2' in x[:16] for x in rcs): note+=' PROJECT EXIT 2'
    else: li,_=r('lint',src)
    rn,f1=r('run',src); pl,f2=r('run',plain(src))
    lines=src.split('\n'); m=told(src,d)
    want=[k for k,l in enumerate(lines,1) if any(f'"{e}"' in l and 'write r' in l and 'procedure' not in l for e in exp)]
    e=lambda p:[x[:150] for x in (p.stderr+p.stdout).decode('utf8','replace').splitlines() if 'only assumed' not in x][:1]
    ids=lambda p:sorted(set(re.findall(r'\[([A-Z]{3}\d{3})\]',(p.stdout+p.stderr).decode('utf8','replace'))))
    ok=m==want
    data=next(iter(f2.values()),pl.stdout) if pl.returncode==0 else None
    fixed=data is not None and data!=b'' and b'\n' not in data and b'\r' not in data
    kind='fixed' if fixed else 'other' if data else 'none'
    if m and kind=='other': ok=False
    if 2 in (ck.returncode,li.returncode,rn.returncode,pl.returncode) or ck.returncode or not li.returncode in (0,1): ok=False; note+=' EXIT CODE'
    if 'PROJECT EXIT 2' in note: ok=False
    # the last part of the text: LINE ADVANCING FILE put where it says
    fs=[f for p in programs(src) for f in p['files'].values() if f['recs'] and 'r' in f['recs']]
    if m and fs and d!='x':
        f=fs[0]; a=f['assign']; o=offers(a,f['fd']); note+=f' offered={o}'
        if o:
            lv=src.replace('assign to '+a,'assign to '+re.sub(r'^((?:external |dynamic )?)',r'\1line advancing file ',a),1)
            lp,lf=r('run',lv); note+=f' with it: {lp.returncode} {lf}'
            if row!=1377 and not (lp.returncode==0 and any(b'\r' in x for x in lf.values())) and '/dev' not in a and 'dev/a' not in a and '/device' not in a: ok=False
            if told(lv,d): ok=False
    lab=f'{lab} [{kind}]'
    shutil.rmtree(w,ignore_errors=True)
    return ok,f'{"ok " if ok else "BAD"}\tFILES-{row}\t{lab}\t{d}\tmodel {m}\twant {want}\tcheck {ck.returncode} {ids(ck)}\tlint {li.returncode} {ids(li)}{note}\trun {rn.returncode} {f1 or rn.stdout[:60]} {e(rn) if rn.returncode else ""}\tall plain {pl.returncode} {f2 or pl.stdout[:60]} {e(pl) if pl.returncode else ""}'
with ThreadPoolExecutor(3) as ex:
    for ok,l in ex.map(one,enumerate(P)): bad+=not ok; print(l,flush=True)
print(len(P),'programs,',bad,'against the rows')
