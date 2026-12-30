import random,subprocess,os,re,sys
H=os.path.expanduser
env=dict(os.environ,LD_LIBRARY_PATH='/home/demo/.local/share/mise/nix/Ww/r/AAAAM-gnucobol-3.2-lib/lib')
C=H('~/.local/share/mise/installs/nix-gnucobol/latest/bin/cobc')
seed=int(sys.argv[1]);random.seed(seed)
# receivers: name, pic, kind, digits, signed ; bytes by std
def size(std,kind,d,s):
    if kind=='native': return {2:1,4:2,9:4,18:8}[d]
    if std in('mf',):
        t=[(2,1),(4,2),(6 if s else 7,3),(9,4),(11 if s else 12,5),(14,6),(16,7),(18,8)]
    elif std=='ibm': t=[(4,2),(9,4),(18,8)]
    else: t=[(2,1),(4,2),(9,4),(18,8)]
    return next(b for n,b in t if d<=n)
R=[]
for d in (2,4,7,9,12,18):
    for s in (0,1):
        R.append(('comp-5',d,s)); R.append(('comp',d,s)); R.append(('zoned',d,s)); R.append(('packed',d,s))
def pic(k,d,s): 
    p=('s' if s else '')+f'9({d})'; return p+{'comp-5':' comp-5','comp':' comp','zoned':'','packed':' comp-3'}[k]
O=[('zoned',1,1),('zoned',5,0),('zoned',9,1),('zoned',10,0),('packed',9,0),('packed',10,1),('comp-5',4,1),('comp-5',9,0),('comp-5',9,1),('comp-5',12,0),('comp-5',18,1),('comp',9,0),('comp',9,1),('comp',10,1)]
def wrap(v,b,s):
    v&=(1<<8*b)-1
    return v-(1<<8*b) if s and v>>(8*b-1) else v
def cut(v,d): return (abs(v)%10**d)*(1 if v>=0 else -1)
cases=[]
for i in range(60):
    r=random.choice(R); o=random.choice(O+[None]*6); verb=random.choice(('add','subtract'))
    old=random.choice([0,1,2,5,99 if r[1]>=2 else 9,random.randrange(10**min(r[1],9))]);
    if r[2] and random.random()<.4: old=-old
    if o:
        big=[0,1,3,7,10**o[1]-1]+([4000000000] if o[0] in('comp-5',) and o[1]==9 and not o[2] else [])
        v=random.choice(big); 
        if o[2] and random.random()<.5: v=-v
    else: v=random.choice([1,3,-1,-3,40000,2147483647,2147483648,-2147483648,-2147483649])
    phr=random.choice(['']*4+['rounded','ose','nose'])
    cases.append((r,o,verb,old,v,phr))
def predict(std,c):
    r,o,verb,old,v,phr=c; k,d,s=r; notcut=k=='comp-5' or k=='comp' and std in('mf','ibm')
    b=size(std,k,d,s) if k in('comp','comp-5') else 0
    if o: ob=size(std,o[0],o[1],o[2]) if o[0] in('comp','comp-5') else 0; small=(ob and ob<=4) or (not ob and o[1]<=9)
    else: small=-2**31<=v<=2**31-1
    sg=1 if verb=='add' else -1
    if phr=='nose' and k=='comp' and notcut: return None
    if k=='packed' and d>=10 and verb=='subtract' and o and ob==4 and not o[2]: return None
    act=small and phr in('','nose')
    amt=v
    if act:
        exc=(k=='packed' and d>=10 and verb=='add') or (k in('comp','comp-5') and not notcut)
        if not exc: amt=wrap(v,4,1)
    t=old+sg*amt
    if phr=='ose': return None
    if act and notcut: return wrap(t,b,s)
    if not s: t=abs(t)
    return ('store',t,b,k,d)
for std in ('default','mf','ibm'):
    ws=[];pd=[]
    for i,(r,o,verb,old,v,phr) in enumerate(cases):
        ws.append(f'01 R{i} pic {pic(*r)}.'); 
        if o: ws.append(f'01 O{i} pic {pic(*o)}.'); pd.append(f'move {v} to O{i}' if abs(v)<10**o[1] else f'compute O{i} = {v}')
        pd.append(f'move {old} to R{i}')
        x=f'O{i}' if o else str(v)
        st=f"{verb} {x} {'to' if verb=='add' else 'from'} R{i}"+(' rounded' if phr=='rounded' else '')
        if phr=='ose': st+=" on size error continue end-"+verb
        if phr=='nose': st+=" not on size error continue end-"+verb
        pd.append(st); ws.append(f'01 E{i} pic -(25)9.'); pd.append(f"compute E{i} = R{i} display '{i} ' E{i} upon sysout")
    open('m.cbl','w').write("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n"+'\n'.join(ws)+"\nprocedure division.\n"+'\n'.join(pd)+"\nstop run.\n")
    q=subprocess.run([C,'-x','-free','-std='+std,'-o','m.exe','m.cbl'],capture_output=True,text=True,env=env)
    if q.returncode: print(std,q.stderr[:400]); continue
    q=subprocess.run(['./m.exe'],capture_output=True,text=True,env=env)
    for l in q.stdout.split('\n'):
        m=re.match(r'(\d+) +(-?\d+)',l)
        if not m: continue
        i,g=int(m[1]),int(m[2]); p=predict(std,cases[i])
        if p is None: continue
        if isinstance(p,tuple):
            _,t,b,k,d=p; notcut=k=='comp-5' or k=='comp' and std in('mf','ibm')
            if notcut: p=wrap(t,b,cases[i][0][2])
            else:
                p=t
                if abs(t)>=10**d: continue   # overflow without phrase: not of the rule
        if g!=p: print('DIFF',std,cases[i],'cobc',g,'rule',p)
