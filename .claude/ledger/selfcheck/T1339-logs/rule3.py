#!/usr/bin/env python3
"""T1339, second design: rule 3 turned round. No owner of an item is asked. Statements are executed in EVERY order; the items, the links, the
lines and all later statements count. U and S are programs of the source with items of their own, which M or a function calls.
Usage: [MUT=<condition left out>] rule3.py <n> <seed>. MUT: two operand alone item inner called 'left out' writes"""
import itertools, os, random, sys
MUT=os.environ.get('MUT',''); ITEMS=['X','Y','K','K2']
# name: (parameters, those which it uses, steps). Steps: compute; set i; show; inner f args; call program
F={'ONE':(1,{0},[('compute',)]),'PUREF':(2,{0,1},[('compute',)]),'BUMP':(2,{0,1},[('compute',),('set',1)]),'CHANGE':(1,{0},[('set',0),('compute',)]),'SHOW':(1,{0},[('show',),('compute',)]),
 'IDLE':(2,{0},[('compute',)]),'VIA':(1,{0},[('inner','PUREF',['VIA.W'])]),'VIAB':(1,{0},[('inner','BUMP',['VIAB.W'])]),'GIVER':(1,{0},[('inner','PUREF',['G.W','G.W'])]),
 'COND':(2,{0,1},[('compute',)]),'CALLS':(1,{0},[('call','S'),('compute',)]),'CALLR':(1,{0},[('call','R'),('compute',)]),'CALLN':(1,{0},[('call','N'),('compute',)])}
P={'U':[('inner','PUREF',['U.V','U.W']),('inner','BUMP',['U.V','U.W'])],'S':[('inner','PUREF',['U.V','S.W'])],'R':[('inner','BUMP',['U.V'])],'N':[('call','R')]}
def steps(name): return P[name] if name in P else F[name][2]
def only(f): return all(s[0]=='compute' or s[0]=='inner' and only(s[1]) for s in steps(f))
def inside(name):
    """(reads a link, links written) by what a function or program contains."""
    r,w=False,set()
    for s in steps(name):
        if s[0]=='inner' and MUT!='inner': a,b=of(s[1],s[2]); r|=a; w|=b
    return r,w
def calls(f): return any(s[0]=='call' or s[0]=='inner' and calls(s[1]) for s in steps(f))
def of(f,args):
    n,uses,_=F[f]; r,w=inside(f)
    # The default: it reads a link unless it gives every argument, calls nothing, and the same holds for each function inside.
    reads=(len(args)<n and MUT!='left out') or (calls(f) and MUT!='called') or r
    return reads, w|{(f,q) for q in range(len(args))}
def read_anywhere(program):
    out=set()
    def see(f,args): out.update((f,q) for q in range(len(args),F[f][0])); walk(f)
    def walk(n):
        for s in steps(n): see(s[1],s[2]) if s[0]=='inner' else walk(s[1]) if s[0]=='call' else None
    for st in program:
        for o in st: see(*o) if isinstance(o,tuple) else walk(o) if o in P else None
    return out
def refused(st,program):
    if st[0] in P: return None
    refs=[o for o in st if isinstance(o,tuple)]
    if sum(not only(f) for f,_ in refs)>1 and MUT!='two': return 'two'
    readers=[r for r in refs if of(*r)[0]]
    if len(refs)>1 and readers and MUT!='alone': return 'alone'
    if len(st)>1 and any(not only(f) for f,_ in readers) and MUT!='item': return 'item'   # one which only computes may stand beside items
    for i,o in enumerate(st):
        if isinstance(o,tuple) and not only(o[0]) and MUT!='operand':
            for j,p in enumerate(st):
                if j!=i and set(p[1] if isinstance(p,tuple) else [p])&set(o[1]): return 'operand'
    seen=set(); there=read_anywhere(program)
    for r in refs:
        w=of(*r)[1]&there
        if w&seen and MUT!='writes': return 'writes'
        seen|=w
    return None
def results(program):
    def execute(st,order,items,link,lines):
        def body(n,place):
            out=0
            for s in steps(n):
                if s[0]=='show': lines.append(items[place(0)])
                elif s[0]=='set': items[place(s[1])]+=1
                elif s[0]=='inner': out=call(s[1],s[2])
                elif s[0]=='call': body(s[1],None)
                else: out=sum(items[place(q)]*(q+1) for q in F[n][1])
            return out
        def call(f,args):
            for q,a in enumerate(args): link[f,q]=a
            return body(f,lambda q:link[f,q])
        return tuple(call(*st[i]) if isinstance(st[i],tuple) else body(st[i],None) if st[i] in P else items[st[i]] for i in order), order
    def go(at,items,link):
        if at==len(program): return {()}
        out=set()
        for order in itertools.permutations(range(len(program[at]))):
            i2,l2,lines=dict(items),dict(link),[]
            try: v,o=execute(program[at],order,i2,l2,lines)
            except KeyError: out.add((('error',at),)); continue
            v=tuple(x for _,x in sorted(zip(o,v)))
            out|={((v,tuple(lines)),)+rest for rest in go(at+1,i2,l2)}
        return out
    return go(0,dict(X=12,Y=30,K=4,K2=50,**{'VIA.W':100,'VIAB.W':100,'G.W':100,'U.V':1,'U.W':100,'S.W':7}),{})
if __name__=='__main__':
    n,seed=int(sys.argv[1]),int(sys.argv[2]); r=random.Random(seed); ok=bad=0; right={}; price={}
    def ref(): f=r.choice(list(F)); m=F[f][0]; return (f,tuple(r.choice(ITEMS) for _ in range(r.choice([m,m,1]))))
    def st(): return [r.choice(list(P))] if r.random()<.2 else [r.choice(ITEMS) if r.random()<.3 else ref() for _ in range(r.choice([1,1,2,2,3]))]
    for _ in range(n):
        p=[st() for _ in range(4)]; why=next((w for w in (refused(s,p) for s in p) if w),None); d=len(results(p))>1
        if why is None:
            ok+=1; bad+=d
            if d and bad<2: print('FAULT',p)
        else: (right if d else price).__setitem__(why,(right if d else price).get(why,0)+1)
    print(f'{n} programs, seed {seed}: {ok} taken, {bad} whose orders differ; refused, orders differ {right}; refused, no order differs {price}'); sys.exit(bool(bad))
