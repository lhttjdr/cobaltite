# T1187: the rule `between` of design/dataflow.md as written (two sets for each count) against the rows, and against the truth.
# A program is a list of nodes: ('c',) changes the count, ('w', name) writes, ('r', name) reads; edges i -> i+1 (or given).
import random
def reach(n, succ, starts):
    seen=set(); todo=list(starts)
    while todo:
        x=todo.pop()
        for y in succ[x]:
            if y not in seen: seen.add(y); todo.append(y)
    return seen
def sets(n, succ, changers):
    pred=[[] for _ in range(n)]
    for a in range(n):
        for b in succ[a]: pred[b].append(a)
    per=[(reach(n,pred,[c]), reach(n,succ,[c])) for c in changers]
    return per
def by_count(per): # the design: one `before` and one `after` for the count
    before=set().union(*[p[0] for p in per]) if per else set(); after=set().union(*[p[1] for p in per]) if per else set()
    return lambda x,y: x in before and y in after
def by_change(per): # pairs by the change: some change c with x -> c -> y
    return lambda x,y: any(x in b and y in a for b,a in per)
def solve(n, succ, writes, between):
    # reaching writes of ONE item which moves (TAIL): a write ends an earlier one unless between(earlier, it)
    inn=[set() for _ in range(n)]; out=[set() for _ in range(n)]; again=True
    while again:
        again=False
        for x in range(n):
            i=set().union(*[out[p] for p in range(n) if x in succ[p]]) if n else set()
            o=set(i)
            if x in writes: o={e for e in o if between(e,x)}|{x}
            if i!=inn[x] or o!=out[x]: inn[x],out[x]=i,o; again=True
    return inn
def truth(n, succ, writes, changers):
    # state (node, write, was the count changed since); a write ends an earlier one iff the count did not change since on that way
    res=[set() for _ in range(n)]
    for w in writes:
        seen=set(); todo=[(s,False) for s in succ[w]]
        while todo:
            x,ch=todo.pop()
            if (x,ch) in seen: continue
            seen.add((x,ch)); res[x].add(w)
            if x in writes and not ch: continue
            todo+= [(s, ch or x in changers) for s in succ[x]]
    return res
rows={
 # row: (nodes of the count, writes of TAIL, reads of TAIL with what the row expects), statements counted from 1
 'DFL-996':([1,3,5],[2,4],{6:{2,4}}), 'DFL-997':([1,5],[2,3],{4:{3},6:{3}}), 'DFL-998 (no change)':([],[2,3],{4:{3}}), 'DFL-1010 (read by G)':([1,3],[2,4],{5:{2,4}}),
}
for name,(ch,wr,exp) in rows.items():
    n=max([*ch,*wr,*exp])+2; succ=[[i+1] if i+1<n else [] for i in range(n)]
    per=sets(n,succ,ch)
    for rule,f in (('by count (design)',by_count(per)),('by change',by_change(per))):
        inn=solve(n,succ,set(wr),f)
        for r,e in exp.items(): print(f"{name}: {rule}: read at {r}: {sorted(inn[r])} expected {sorted(e)} {'ok' if inn[r]==e else 'WRONG'}")
random.seed(1); N=4000; less={'count':0,'change':0}; more={'count':0,'change':0}
for _ in range(N):
    n=random.randint(4,9); succ=[[] for _ in range(n)]
    for i in range(n-1):
        succ[i].append(i+1)
        if random.random()<.25: succ[i].append(random.randrange(n))
    kinds=[random.choice('cwwr') for _ in range(n)]
    ch=[i for i in range(n) if kinds[i]=='c']; wr={i for i in range(n) if kinds[i]=='w'}
    per=sets(n,succ,ch); t=truth(n,succ,wr,set(ch))
    for k,f in (('count',by_count(per)),('change',by_change(per))):
        inn=solve(n,succ,wr,f)
        less[k]+=any(t[r]-inn[r] for r in range(n) if kinds[r]=='r'); more[k]+=any(inn[r]-t[r] for r in range(n) if kinds[r]=='r')
print(f"{N} random programs with branches and loops, seed 1: an edge lost: {less}; an edge too much: {more}")
