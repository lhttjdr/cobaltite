import random,subprocess,re,sys
from fractions import Fraction as F
from t import C,env
random.seed(int(sys.argv[1]))
STD=('default','acu','rm','mf','ibm','mvs')
def size(std,k,d,s):
    if k=='long': return {4:2,9:4,18:8}[d]
    if std=='mf': t=[(2,1),(4,2),(6 if s else 7,3),(9,4),(11 if s else 12,5),(14,6),(16,7),(18,8)]
    elif std in('ibm','mvs'): t=[(4,2),(9,4),(18,8)]
    else: t=[(2,1),(4,2),(9,4),(18,8)]
    return next(b for n,b in t if d<=n)
def bits(v,b,s):
    v%=1<<8*b; return v-(1<<8*b) if s and v>>(8*b-1) else v
cut=lambda std:std in('default','acu','rm')
RK=('comp-5','comp','comp-4','binary','long','zoned','packed','comp-6')
cases=[]
for i in range(70):
    k=random.choice(RK); d=random.choice((4,9,12,18)) if k!='long' else random.choice((4,9,18)); s=random.randrange(2) if k!='comp-6' else 0
    ops=[]
    form=random.choice(('one',)*5+('lits','item0','0item','two','vary'))
    def item():
        kk=random.choice(('comp-5','comp','zoned','packed')); dd=random.choice((4,9,10,18)); ss=random.randrange(2); v=random.choice((1,7,99,9999))
        if kk=='comp-5' and dd==9 and not ss and random.random()<.5: v=4000000000
        return (kk,dd,ss,v*(random.choice((1,-1)) if ss else 1))
    if form=='one': ops=[item()] if random.random()<.7 else [random.choice((1,7,-7,2147483647,2147483648,40000))]
    if form=='lits': ops=[3,4]
    if form=='item0': ops=[item(),0]
    if form=='0item': ops=[0,item()]
    if form=='two': ops=[item(),2]
    if form=='vary': ops=[random.choice((-7,7))]
    cases.append((k,d,s,form,ops,random.choice(('add','subtract')) if form!='vary' else 'add',random.choice((0,2,5,1234)),random.choice(('','','','rounded','ose','nose')) if form!='vary' else ''))
def small(std,o): return -2**31<o<2**31 if isinstance(o,int) else (size(std,o[0],o[1],o[2])<=4 if o[0] in('comp-5','comp') else o[1]<=9)
def pred(std,c):
    k,d,s,form,ops,verb,old,ph=c; binr=k in('comp-5','comp','comp-4','binary','long'); nat=k in('comp-5','long')
    nc=nat or binr and not cut(std); b=size(std,k,d,s) if binr else 0
    val=lambda o:o if isinstance(o,int) else o[3]
    tot=sum(map(val,ops))
    if form in('one','vary'): one=small(std,ops[0])
    elif form=='lits': one=std!='acu'
    elif form=='item0': one=small(std,ops[0]) and std!='acu'
    else: one=False
    ok=one and ph=='' or one and ph=='nose' and nat
    sg=1 if verb=='add' else -1
    if ok and (nc or form=='vary' and binr): return bits(old+sg*tot,b,s)
    big=[o for o in ops if not isinstance(o,int) and o[3]==4000000000]
    if k in('packed','comp-6') and d>=10 and one and big or k=='packed' and d>=10 and one and not isinstance(ops[0],int) and ops[0][0] in('comp-5','comp') and size(std,*ops[0][:3])==4 and not ops[0][2]: return None
    amt=sg*tot
    if ok and not(binr and not nc): amt=bits(amt,4,1)
    r=old+amt
    if not s: r=abs(r)
    lim=10**d if not nc else (1<<8*b-s)
    if abs(r)>=lim:
        if nat and ph=='nose' or nc and ph in('','rounded'): return bits(r,b,s)
        if ph in('nose','ose'): return old
        return None
    return r
bad=0
for std in STD:
    ws=[];pd=[]
    for i,(k,d,s,form,ops,verb,old,ph) in enumerate(cases):
        n=f'{"s" if s else ""}9({d})'; u={'zoned':'','packed':' comp-3','long':None}.get(k,' '+k)
        ws.append(f'01 R{i} '+(f'binary-{ {4:"short",9:"long",18:"double"}[d]}{" signed" if s else " unsigned"}.' if k=='long' else f'pic {n}{u}.'))
        x=[]
        for j,o in enumerate(ops):
            if isinstance(o,int): x.append(str(o))
            else:
                ws.append(f'01 O{i}-{j} pic {"s" if o[2] else ""}9({o[1]}){ {"zoned":"","packed":" comp-3"}.get(o[0]," "+o[0])}.'); pd.append(f'compute O{i}-{j} = {o[3]}'); x.append(f'O{i}-{j}')
        ws.append(f'01 E{i} pic -(25)9.')
        if form=='vary': pd.append(f'move 0 to T perform varying R{i} from {old} by {ops[0]} until T = 1 move 1 to T end-perform')
        else:
            st=f"{verb} {' '.join(x)} {'to' if verb=='add' else 'from'} R{i}"+(' rounded' if ph=='rounded' else ''); 
            pd.append(f'move {old} to R{i}'); pd.append(st+(' on size error' if ph=='ose' else ' not on size error' if ph=='nose' else '')+(f' continue end-{verb}' if ph in('ose','nose') else ''))
        pd.append(f"compute E{i} = R{i} display '{i} ' E{i} upon sysout")
    open('m.cbl','w').write("identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 T pic 9.\n"+'\n'.join(ws)+"\nprocedure division.\n"+'\n'.join(pd)+"\nstop run.\n")
    q=subprocess.run([C,'-x','-free','-std='+std,'-o','m.exe','m.cbl'],capture_output=True,text=True,env=env,timeout=60)
    if q.returncode: print(std,q.stderr[:300]); continue
    q=subprocess.run(['./m.exe'],capture_output=True,text=True,env=env,timeout=20); n=0
    for l in q.stdout.split('\n'):
        m=re.match(r'(\d+) +(-?\d+)$',l)
        if m:
            i=int(m[1]); p=pred(std,cases[i]); n+=1
            if p is not None and p!=int(m[2]): print('DIFF',std,cases[i],'cobc',m[2],'rule',p)
    if n<70: print(std,'only',n,q.stderr[:80])
