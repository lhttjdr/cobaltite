# python3 -I selfcheck/T1271-logs/why.py: pairs by the single change (between_model.py of T1187) against each way on its own: the smallest flow with an edge too much
import runpy,sys,io,contextlib,random,itertools,os
with contextlib.redirect_stdout(io.StringIO()): m=runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../T1187-logs/between_model.py'))
def planes(n,succ,wr,ch): # two bits for each write: it is there; the count has changed since
    out=[(set(),set())]*n; again=True
    while again:
        again=False
        for x in range(n):
            a=set().union(*[out[p][0] for p in range(n) if x in succ[p]]); b=set().union(*[out[p][1] for p in range(n) if x in succ[p]])
            # fresh and changed
            if x in ch: a,b=set(),a|b
            if x in wr: a={x}
            if (a,b)!=out[x]: out[x]=(a,b); again=True
    return [set().union(*[out[p][0]|out[p][1] for p in range(n) if x in succ[p]]) for x in range(n)]
found=None
for n in range(3,6):
    for kinds in itertools.product('cwr',repeat=n):
        for extra in itertools.product(range(-1,n),repeat=n-1):
            if sum(e>=0 for e in extra)>1: continue
            succ=[[i+1]+([extra[i]] if extra[i]>=0 else []) for i in range(n-1)]+[[]]
            ch=[i for i in range(n) if kinds[i]=='c']; wr={i for i in range(n) if kinds[i]=='w'}
            t=m['truth'](n,succ,wr,set(ch)); p=m['solve'](n,succ,wr,m['by_change'](m['sets'](n,succ,ch)))
            d=[(r+1,{e+1 for e in p[r]-t[r]}) for r in range(n) if kinds[r]=='r' and p[r]-t[r]]
            if d and not found: found=(n,kinds,[[y+1 for y in s] for s in succ],d)
    if found: break
print('smallest flow with an edge too much, pairs by the change: nodes',found[0],found[1],'next',found[2],'read and writes too many',found[3])
random.seed(1); bad={'pairs':0,'planes':0,'planes lose':0}
for _ in range(4000):
    n=random.randint(4,9); succ=[[] for _ in range(n)]
    for i in range(n-1):
        succ[i].append(i+1)
        if random.random()<.25: succ[i].append(random.randrange(n))
    k=[random.choice('cwwr') for _ in range(n)]; ch={i for i in range(n) if k[i]=='c'}; wr={i for i in range(n) if k[i]=='w'}
    t=m['truth'](n,succ,wr,ch); a=m['solve'](n,succ,wr,m['by_change'](m['sets'](n,succ,list(ch)))); b=planes(n,succ,wr,ch); R=[r for r in range(n) if k[r]=='r']
    bad['pairs']+=any(a[r]-t[r] for r in R); bad['planes']+=any(b[r]-t[r] for r in R); bad['planes lose']+=any(t[r]-b[r] for r in R)
print('the 4000 flows of between_model.py, with an edge too much or lost:',bad)
