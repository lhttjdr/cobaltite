import sys,subprocess,re,os,shutil,concurrent.futures as cf
B=os.environ.get('BIN','/home/demo/Workspaces/koopa-rs/target/debug/cobaltite')
H=os.path.dirname(os.path.abspath(__file__))
mode=sys.argv[1]; pick=sys.argv[2:]          # today | model
cases=[]
for c in open(H+'/'+os.environ.get('CASES','cases.txt')).read()[4:].split('\n=== '):
    L=c.split('\n'); m=re.match(r'--- sql (\S+) dialects (\S+)(?: options (.*))?',L[1]); S={'':[]}; k=''
    for l in L[2:]:
        if l.startswith('--- '): k=l[4:]; S[k]=[]
        else: S[k].append(l)
    cases.append((L[0],m[1].split(','),m[2].split(','),(m[3] or '').split(),{k:'\n'.join(v)+'\n' for k,v in S.items()}))
HEAD='''       IDENTIFICATION DIVISION.
       PROGRAM-ID. J.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 CODE-SHOWN PIC -(5)9.
'''
def model(s):
    s=re.sub(r'(PIC [XA]\(\d+\)) JUST(?:IFIED RIGHT)?',r'\1',s)
    return s.replace('MOVE "AB" TO A-T','MOVE "   AB" TO A-T')
def one(a):
    title,sql,d,opts,S=a; id=title.split()[0]
    f=f'{H}/work/{mode}/{id}-{sql.replace(":","-")}-{d}'; shutil.rmtree(f,ignore_errors=True); os.makedirs(f+'/java')
    src=HEAD+(model(S['']) if mode=='model' else S['']); open(f+'/a.cbl','w').write(src)
    bad=[l for l in src.split('\n') if len(l)>72]
    open(f+'/in.toml','w').write('format = 1\n'+S.get('input',''))
    for k,v in S.items():
        if k.startswith('file '): open(f+'/'+k[5:],'w').write(v)
    env={**os.environ,'COBALTITE_INPUT':'in.toml'}
    def r(*c): 
        p=subprocess.run(c,cwd=f,env=env,capture_output=True,text=True,stdin=subprocess.DEVNULL); return p.returncode,p.stdout.rstrip()+('' if p.returncode==0 and p.stdout else '\n'+p.stderr.rstrip())
    ask=lambda c,*m: r(B,c,'a.cbl','--dialect',d,'--preprocess','-I','.','--sql',sql,*opts,*m)
    out={'run':ask('run','--input','in.toml'),'check':ask('check'),'check-run':r(B,'check','--for','run','a.cbl','--dialect',d,'--preprocess','-I','.','--sql',sql,*opts),'lint':ask('lint')}
    if os.environ.get('RUN'): return title,sql,d,out,S,bad
    j=ask('java','-o','java')
    if j[0]==0:
        fs=[f'java/{x}' for x in os.listdir(f+'/java')]
        j=r('javac','-encoding','UTF-8','-nowarn','-d','java',*fs)
        if j[0]==0: j=r('java','-cp','java','J')
    out['java']=j
    if NAT:
        c=ask('compile',*NAT,'-o','made'); out['compiled']=r('./made') if c[0]==0 else c
    return title,sql,d,out,S,bad
NAT=os.environ.get('NAT','').split()
jobs=[(t,s,d,o,S) for t,q,ds,o,S in cases if not pick or any(t.startswith(p) for p in pick) for s in (q[-1:] if os.environ.get('LAST') else q) for d in (ds if os.environ.get('ALL') else ds[:1])]
with cf.ThreadPoolExecutor(3) as ex:
    for t,s,d,out,S,bad in ex.map(one,jobs):
        exp=S.get('out','').strip(); tl=[l.split(' ',1) for l in S.get('told','').strip().split('\n') if l]
        print(f'## {t} | {s} {d} {mode}'+(' LONG LINE' if bad else ''))
        for w in ('run','compiled','java'):
            if w not in out: continue
            rc,o=out[w]; o='\n'.join(x.rstrip() for x in o.split('\n')); e='\n'.join(x.rstrip() for x in S.get('out','').rstrip().split('\n'))
            ok = (o.rstrip()==e and rc==0) if exp and exp!='?' else all(o.count(x)==int(n) for n,x in tl) if tl else None
            print(f'  {w}: {"ok" if ok else "DIFF" if ok is False else "-"} exit {rc} '+('' if ok and exp else o[:420].replace('\n',' / ')))
        for w in ('check','check-run','lint'):
            rc,o=out[w]; h=[l for l in o.split('\n') if re.search('not supported|not allowed|cannot be|PCB|USQ|declared in',l)]
            print(f'  {w}: exit {rc} '+(h[0][:260] if h else 'no refusal'))
