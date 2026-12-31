# python3 -I selfcheck/T1271-logs/model.py [flows]: the rule of design/dataflow.md "An item which the count moves", as a model; no product code.
#   analysis   the bits of the design: for each write one plane "there" and one plane for each count "changed since"
#   abstract   the same questions asked of each way on its own, with the set of the counts changed since (what bits can know at best)
#   run        the program executed with bytes and values of the counts, along random ways: where each byte read comes from
import random, itertools, sys, time
class Rec:
    """A record: (name, size, (least, most, count) or None, children). `redefined`: a second description of fixed bytes."""
    def __init__(s, tree, full=()): # full: groups with their counts in them, which are written in their greatest length
        s.full=set(full); s.i={}; s.root=tree[0]
        def walk(t,up,tabs):
            n,size,occ,kids=t; tabs=tabs+[n] if occ else tabs; s.i[n]=dict(size=size,occ=occ,kids=[k[0] for k in kids],up=up,tabs=tabs)
            for k in kids: walk(k,n,tabs)
        walk(tree,None,[]); s.counts=sorted({x['occ'][2] for x in s.i.values() if x['occ'] and x['occ'][2]})
        s.lim={x['occ'][2]:(x['occ'][0],x['occ'][1]) for x in s.i.values() if x['occ'] and x['occ'][2]}
        s.all=[dict(zip(s.counts,v)) for v in itertools.product(*[range(a,b+1) for a,b in (s.lim[c] for c in s.counts)])]
        s.memo={}
    def one(s,n,v):  # the length of one occurrence
        x=s.i[n]; return sum(s.total(k,v) for k in x['kids']) if x['kids'] else x['size']
    def total(s,n,v):
        o=s.i[n]['occ']; return s.one(n,v)*(1 if not o else (v[o[2]] if o[2] else o[1]))
    def at(s,ref,v):  # the bytes of a reference with its subscripts (None: any) under these counts; None outside of the table
        n,sub=ref; x=s.i[n]; off=0; k=len(x['tabs'])-1; m=n
        while m:
            y=s.i[m]
            if y['occ']:
                if sub[k] is None or sub[k]>(v[y['occ'][2]] if y['occ'][2] else y['occ'][1]): return None
                off+=(sub[k]-1)*s.one(m,v); k-=1
            if y['up']:
                for sib in s.i[y['up']]['kids']:
                    if sib==m: break
                    off+=s.total(sib,v)
            m=y['up']
        return (off,off+s.one(n,v))
    def placed(s,n):  # `placing`: the counts of the tables before it in each group around it, and in the elements of a table around it or of itself
        out=set(); inner=lambda m,self_too:{c for k in s.i[m]['kids'] for c in inner(k,True)}|({s.i[m]['occ'][2]} if self_too and s.i[m]['occ'] and s.i[m]['occ'][2] else set()); m=n
        while m:
            if s.i[m]['occ']: out|=inner(m,False)
            up=s.i[m]['up']
            if up:
                for sib in s.i[up]['kids']:
                    if sib==m: break
                    out|=inner(sib,True)
            m=up
        return out
    def room(s,ref):  # all bytes which it can be in; a subscript which is not known: each occurrence
        if ref not in s.memo:
            r=[]
            tabs=s.i[ref[0]]['tabs']; tops=[range(1,s.i[t]['occ'][1]+1) if k is None else [k] for t,k in zip(tabs,ref[1])]
            for sub in itertools.product(*tops):
                r+=[b for v in s.all for b in [s.at((ref[0],sub),v)] if b]
            s.memo[ref]=(min(a for a,_ in r),max(b for _,b in r)) if r else (0,0)
        return s.memo[ref]
    def inside(s,a,b):  # a is b or in it
        while a and a!=b: a=s.i[a]['up']
        return a==b
meet=lambda a,b:a[0]<b[1] and b[0]<a[1]
class Rule:
    """The questions of the design about two references: ('n',subscripts) of the record, or ('=',from,to) of a redefinition of fixed bytes."""
    def __init__(s,rec): s.r=rec
    def c(s,x): return frozenset() if x[0]=='=' else frozenset(s.r.placed(x[0]))
    def room(s,x): return (x[1],x[2]) if x[0]=='=' else s.r.room(x)
    def top(s,x): # the bytes by the layout, that of the greatest counts
        return (x[1],x[2]) if x[0]=='=' else s.r.at(x,{c:s.r.lim[c][1] for c in s.r.counts}) if None not in x[1] else None
    def share(s,e,r): return e[0]=='=' or r[0]=='=' or s.r.inside(e[0],r[0]) or s.r.inside(r[0],e[0])
    def still(s,e,r): # they can have bytes in common while no count changes
        if not s.share(e,r): return False
        if s.c(e)==s.c(r) and s.c(e) and s.top(e) and s.top(r): return meet(s.top(e),s.top(r))
        return meet(s.room(e),s.room(r))
    def moved(s,e,r): return meet(s.room(e),s.room(r))
    def ends(s,w,e): # w surely covers e while no count of w changes
        if w[0]=='=': a=s.room(e); return w[1]<=a[0] and a[1]<=w[2]
        if None in w[1]: return False
        if e[0]!='=' and s.r.inside(e[0],w[0]) and tuple(e[1][:len(w[1])])==tuple(w[1]): # the same or in it, and the same occurrence
            return True if not s.varies(w) or w[0] in s.r.full else not s.c(w) and s.room(e)[1]<=s.room(w)[0]+s.least(w)
        if s.c(w): return False
        a=s.room(e); b=s.room(w); return b[0]<=a[0] and a[1]<=b[0]+s.least(w)
    def least(s,w): return min(b-a for v in s.r.all for x in [s.r.at(w,v)] if x for a,b in [x])
    def varies(s,w): # the length of what is written depends on a count: only the least of it is sure
        return len({b-a for v in s.r.all for x in [s.r.at(w,v)] if x for a,b in [x]})>1
# A statement: a list of steps ('chg',count) ('w',ref) ('r',ref) in their order, or with 'any' before it: no order is known; ('once',ref): read before all.
def norm(st): return (st[0]=='any', st[1:] if st[0]=='any' else st) if st else (False,[])
def analysis(rule,prog,succ,shared=False):
    # shared: as shared.rs, without the order: a count which changes anywhere has changed since each write
    n=len(prog); cs=rule.r.counts; ident={}; anywhere={o[1] for st in prog for o in norm(st)[1] if o[0]=='chg'} if shared else set()  # each write is a def (node,k)
    for x,st in enumerate(prog):
        for k,o in enumerate(norm(st)[1]):
            if o[0]=='w': ident[(x,k)]=o[1]
    pred=[[] for _ in range(n)]
    for a in range(n):
        for b in succ[a]: pred[b].append(a)
    empty=lambda:{'+':set(),**{c:set() for c in cs}}
    join=lambda l:{p:set().union(*[q[p] for q in l]) if l else set() for p in ['+',*cs]}
    def chg(s,c): s[c]|=s['+']
    def write(s,d,ref):
        C=rule.c(ref)
        for e in list(s['+']):
            if rule.ends(ref,ident[e]) and not any(e in s[c] for c in C) and not C&anywhere:
                for p in s: s[p].discard(e)
        for c in anywhere: s[c].add(d)
        s['+'].add(d) # what it wrote in an earlier round stays with its planes, unless it has just ended it itself
    reads=[]
    def look(s,x,ref):
        for e in s['+']:
            C=rule.c(ident[e])|rule.c(ref)
            if rule.still(ident[e],ref) or any(e in s[c] for c in C) and rule.moved(ident[e],ref): reads.append((x,ref,e[0]))
    def step(x,i,see=False):
        s={p:set(v) for p,v in i.items()}; free,ops=norm(prog[x])
        if see:
            for o in ops:
                if o[0]=='once': look(s,x,o[1])
        if not free:
            for k,o in enumerate(ops):
                if o[0]=='chg': chg(s,o[1])
                elif o[0]=='w': write(s,(x,k),o[1])
                elif o[0]=='r' and see: look(s,x,o[1])
            return s
        # no order: everything has changed before each write and each read, and after each write; a write of it can be there at each read
        ch=[o[1] for o in ops if o[0]=='chg']
        for c in ch: chg(s,c)
        ws=[((x,k),o[1]) for k,o in enumerate(ops) if o[0]=='w']
        for d,ref in ws:
            if len(ws)==1: write(s,d,ref)
            else: [s[p].add(d) for p in ['+',*anywhere]]
        for c in ch: chg(s,c)
        if see:
            t={p:s[p]|i[p] for p in s}
            for c in ch: chg(t,c)
            for o in ops:
                if o[0]=='r': look(t,x,o[1])
        return s
    out=[empty() for _ in range(n)]; todo=set(range(n)); steps=0
    while todo:
        x=min(todo); todo.discard(x); steps+=1; new=step(x,join([out[p] for p in pred[x]]))
        if new!=out[x]: out[x]=new; todo|=set(succ[x])
    for x in range(n): step(x,join([out[p] for p in pred[x]]),True)
    return set(reads)
def abstract(rule,prog,succ):
    """Each way on its own: (node, write, the set of counts changed since). For statements in order only."""
    ident={(x,k):o[1] for x,st in enumerate(prog) for k,o in enumerate(norm(st)[1]) if o[0]=='w'}; got=set()
    for (x0,k0),ref in ident.items():
        seen=set(); todo=[(x0,k0+1,frozenset())]
        while todo:
            x,k,ch=todo.pop()
            if (x,k,ch) in seen: continue
            seen.add((x,k,ch)); ops=norm(prog[x])[1]
            if k==0:
                for o in ops:
                    if o[0]=='once' and (rule.still(ref,o[1]) or ch&(rule.c(ref)|rule.c(o[1])) and rule.moved(ref,o[1])): got.add((x,o[1],x0))
            if k>=len(ops): todo+=[(s,0,ch) for s in succ[x]]; continue
            o=ops[k]
            if o[0]=='chg': ch=ch|{o[1]}
            if o[0]=='r' and (rule.still(ref,o[1]) or ch&(rule.c(ref)|rule.c(o[1])) and rule.moved(ref,o[1])): got.add((x,o[1],x0))
            if o[0]=='w' and rule.ends(o[1],ref) and not ch&rule.c(o[1]): continue
            todo.append((x,k+1,ch))
    return got
def run(rec,prog,succ,rng,length=40):
    """One way with values: which statement wrote each byte which is read."""
    v={c:rng.randint(*rec.lim[c]) for c in rec.counts}; mem={}; got=set(); x=0
    where=lambda ref:(ref[1],ref[2]) if ref[0]=='=' else rec.at((ref[0],tuple(rng.randint(1,3) if k is None else k for k in ref[1])),v)
    for _ in range(length):
        free,ops=norm(prog[x]); ops=list(ops)
        for o in ops:
            if o[0]=='once':
                b=where(o[1])
                if not b: return got
                got|={(x,o[1],mem[i]) for i in range(*(b or (0,0))) if i in mem}
        if free: rng.shuffle(ops)
        for o in ops:
            if o[0]=='chg': v[o[1]]=rng.randint(*rec.lim[o[1]])
            elif o[0] in 'wr':
                b=where(o[1])
                if not b: return got # a subscript outside of the table: the program is wrong, and what it does then is told by no page
                if o[0]=='w' and o[1][0] in rec.full: b=(b[0],b[0]+max(rec.total(o[1][0],y) for y in rec.all))
                for i in range(*(b or (0,0))):
                    if o[0]=='w': mem[i]=x
                    elif i in mem: got.add((x,o[1],mem[i]))
        if not succ[x]: break
        x=rng.choice(succ[x])
    return got
flat=lambda tail,t2=False,full=():Rec(('G',0,None,[('A',1,None,[]),('T',1,(2,5,'N'),[]),('TAIL',tail,None,[]),*([('T2',1,(1,3,'M'),[])] if t2 else []),('TAIL2',2,None,[])]),full)
nest=Rec(('H',0,None,[('E',0,(3,3,None),[('C',1,(1,5,'M'),[]),('K',2,None,[])])]))
A,TL,TL2,G=('A',()),('TAIL',()),('TAIL2',()),('G',()); T=lambda k:('T',(k,)); line=lambda n:[[i+1] for i in range(n-1)]+[[]]
w=lambda r:[('w',r)]; r=lambda x:[('r',x)]; N=[('chg','N')]; M=[('chg','M')]; o=[]
# row, record, statements, ways (None: one after the other), reads with the statements which the row expects
ROWS=[
('DFL-993, 994, 1007',flat(2),[N,w(T(1)),w(T(3)),w(T(4)),N,r(TL)],None,{(6,TL):{3,4}}),
('DFL-995',flat(2),[N,w(TL),N,r(T(3)),r(T(1)),r(A)],None,{(4,T(3)):{2},(5,T(1)):set(),(6,A):set()}),
('DFL-996',flat(3),[N,w(TL),N,w(TL),N,r(TL)],None,{(6,TL):{2,4}}),
('DFL-997',flat(2),[N,w(TL),w(TL),r(TL),N,r(TL)],None,{(4,TL):{3},(6,TL):{3}}),
('DFL-998',flat(2),[w(T(3)),w(TL),w(TL),r(TL),r(T(3))],None,{(4,TL):{3},(5,T(3)):{1}}),
('DFL-1000',flat(2),[N,w(TL2),N,r(TL)],None,{(4,TL):{2}}),
('DFL-1001',flat(2),[N,w(('T',(None,))),r(TL),N,o],[[1],[2],[3],[1,4],[]],{(3,TL):{2}}),
('DFL-1002',flat(2,False,['G']),[N,w(T(3)),w(TL),['any',('w',G),('chg','N')],r(TL)],None,{(5,TL):{4}}),
('DFL-1003',flat(2),[w(T(3)),N,r(TL)],None,{(3,TL):{1}}),
('DFL-1006',nest,[M,w(('C',(1,4))),M,r(('K',(1,))),M,r(('C',(2,1)))],None,{(4,('K',(1,))):{2},(6,('C',(2,1))):{2}}),
('DFL-1008',flat(1),[N,w(T(3)),[('chg','N'),('r',TL),('w',TL)]],None,{(3,TL):{2}}),
('DFL-1009: the count changes on the way to the next call',flat(2),[r(TL),w(T(3)),N],[[1],[2],[0]],{(1,TL):{2}}),
('DFL-1010',flat(2),[N,w(TL),N,w(TL),r(G)],None,{(5,G):{2,4}}),
('DFL-1028',flat(1),[N,[('w',TL),('chg','N')],r(T(3))],None,{(3,T(3)):{2}}),
('DFL-1035',flat(1),[N,[('chg','N'),('w',TL)],r(T(3))],None,{(3,T(3)):set()}),
('DFL-1036, 1037, 1038',flat(1),[N,['any',('w',TL),('chg','N')],r(T(3))],None,{(3,T(3)):{2}}),
('DFL-1039',flat(1),[N,[('w',TL),('chg','N')],r(T(3))],None,{(3,T(3)):{2}}),
('DFL-1040',flat(1),[N,w(T(3)),[('r',TL),('w',TL),('chg','N')]],None,{(3,TL):set()}),
('DFL-1029, own record',flat(1,True),[N,w(TL),M,w(TL),r(TL)],None,{(5,TL):{4}}),
('DFL-1029, TAIL2 is moved by both',flat(1,True),[N,w(TL2),M,w(TL2),r(TL2)],None,{(5,TL2):{2,4}}),
('DFL-1030',flat(1),[N,w(T(3)),w(TL),[('once',TL),('chg','N')]],None,{(4,TL):{3}}),
('DFL-1042',flat(1),[N,w(TL2),w(TL),o,['any',('r',TL),('chg','N')]],None,{(5,TL):{2,3}}),
('DFL-1043',flat(1),[N,['any',('w',TL),('chg','N')],r(T(3))],None,{(3,T(3)):{2}}),
('DFL-1044',flat(1),[N,w(TL2),['any',('r',TL),('w',TL),('chg','N')]],None,{(3,TL):{2,3}}),
('DFL-1045',flat(1),[N,w(T(3)),['any',('r',TL),('chg','N')]],None,{(3,TL):{2}}),
('DFL-1046',flat(1),[N,w(T(3)),['any',('r',TL),('chg','N')]],None,{(3,TL):{2}}),
('DFL-1047',flat(1),[N,o,w(T(3)),['any',('r',TL),('chg','N')]],None,{(4,TL):{3}}),
('DFL-1048',flat(1),[N,w(T(3)),o,['any',('r',TL),('chg','N')]],None,{(4,TL):{2}}),
('DFL-1049',flat(1),[N,w(T(3)),[('once',TL),('chg','N')]],None,{(3,TL):set()}),
('DFL-1055 (B1, R10)',flat(1),[N,w(T(3)),w(TL),[('chg','N'),('r',TL)]],None,{(4,TL):{2,3}}),
('DFL-1057 (E5)',flat(1),[N,w(T(3)),w(TL),[('chg','N'),('r',TL)]],None,{(4,TL):{2,3}}),
('DFL-1056 (B2)',flat(1),[N,w(T(3)),['any',('once',TL2),('r',TL),('chg','N')]],None,{(3,TL):{2},(3,TL2):set()}),
('DFL-1055, the other order',flat(1),[N,w(T(3)),w(TL),[('r',TL),('chg','N')]],None,{(4,TL):{3}}),
('DFL-1058 (E4): the VALUE again at the next call',flat(2),[r(TL),N,w(T(3)),N],[[1],[2],[3],[0]],{(1,TL):{3}}),
('DFL-1059: R1 is A and T, R2 is TAIL',Rec(('G',0,None,[('R1',0,None,[('A',1,None,[]),('T',1,(2,5,'N'),[])]),('TAIL',2,None,[]),('TAIL2',2,None,[])])),[N,w(('R1',())),N,r(TL),r(A),w(TL),r(TL)],None,{(4,TL):{2},(5,A):{2},(7,TL):{2,6}}),
('DFL-1063',flat(2),[N,w(TL),['any',('chg','N'),('w',TL)],N,r(T(3))],None,{(5,T(3)):{2,3}}),
('DFL-1060',flat(2),[o,N,w(TL),w(TL),r(TL),o],[[1],[2],[3],[4],[1,5],[]],{(5,TL):{4}}),
('DFL-1061',flat(2),[o,w(('T',(None,))),r(TL),N,o],[[1],[2],[3],[1,4],[]],{(3,TL):{2}}),
('DFL-1062 (E3)',flat(2),[w(T(3)),N,r(TL)],None,{(3,TL):{1}}),
]
SHARED=[ # GLOBAL and EXTERNAL
('DFL-1041, 1004: DFL-1028',flat(1),[N,[('w',TL),('chg','N')],r(T(3))],None,{(3,T(3)):{2}}),
('DFL-1041: DFL-1029',flat(1,True),[N,w(TL),M,w(TL),r(TL)],None,{(5,TL):{2,4}}),
('DFL-1041: DFL-1029, N has only its VALUE',flat(1,True),[w(TL),M,w(TL),r(TL)],None,{(4,TL):{3}}),
('DFL-1041: DFL-1030',flat(1),[N,w(T(3)),w(TL),[('once',TL),('chg','N')]],None,{(4,TL):{2,3}}),
]
def rows():
    bad=0
    for name,rec,prog,succ,exp,sh in [(*x,False) for x in ROWS]+[(*x,True) for x in SHARED]:
        succ=succ or line(len(prog)); rule=Rule(rec); got=analysis(rule,prog,succ,sh)
        for (x,ref),want in exp.items():
            has={e+1 for y,q,e in got if (y+1,q)==(x,ref)}; ok=has==want; bad+=not ok
            print(f"{name}: statement {x} reads {ref[0]}{list(ref[1]) or ''}: {sorted(has)} expected {sorted(want)} {'ok' if ok else 'WRONG'}")
    print(f'{len(ROWS)+len(SHARED)} programs of rows, {bad} wrong')
def flows(n,rec,refs,counts,free,seed,lines=(4,10)):
    rng=random.Random(seed); lost=more=wrong=less=0; rule=Rule(rec); edges=extra=0; ex=None
    for _ in range(n):
        k=rng.randint(*lines); succ=[[] for _ in range(k)]
        for i in range(k-1):
            succ[i].append(i+1)
            if rng.random()<.25: succ[i].append(rng.randrange(k))
        def st():
            q=[(lambda z:('chg',rng.choice(counts)) if z<.3 else ('w' if z<.65 else 'r',rng.choice(refs)))(rng.random()) for _ in range(rng.choice([1,1,1,2,3]))]
            if len(q)>1 and rng.random()<.3: q=[('once',rng.choice(refs))]+q
            return ['any']+q if free and len(q)>1 and rng.random()<.5 else q
        prog=[st() for _ in range(k)]; got=analysis(rule,prog,succ)
        ran=set().union(*[run(rec,prog,succ,rng) for _ in range(25)]); glob=analysis(rule,prog,succ,True)
        if ran-got or ran-glob or got-glob: wrong+=1; ex=ex or (prog,succ,sorted(ran-got,key=str)[:2])
        if not free:
            t=abstract(rule,prog,succ); lost+=bool(t-got); more+=bool(got-t); edges+=len(t); extra+=len(got-t)
    return wrong,lost,more,edges,extra,ex
if __name__=='__main__':
    print('Rows without a program here: 994, 999, 1007 (which dialects move: 993 or no change), 1005 (as 1003: the CALL is the change), 1011 (check), 1031 (time)')
    rows(); n=int(sys.argv[1]) if len(sys.argv)>1 else 4000
    red=[('=',0,14),('=',3,4),('=',5,7)]
    for what,rec,refs,counts,free in [
        ('one count, statements in order',flat(2),[A,T(1),T(3),T(4),('T',(None,)),TL,TL2,G]+red,['N'],False),
        ('one count, no order in some statements',flat(2),[A,T(1),T(3),T(4),('T',(None,)),TL,TL2,G]+red,['N'],True),
        ('one count which is in the group',flat(2,False,['G']),[A,T(1),T(3),T(4),TL,TL2,G]+red,['N'],True),
        ('two counts, statements in order',flat(2,True),[A,T(1),T(3),TL,('T2',(1,)),('T2',(3,)),TL2,G]+red,['N','M'],False),
        ('two counts, no order in some statements',flat(2,True),[A,T(1),T(3),TL,('T2',(1,)),('T2',(3,)),TL2,G]+red,['N','M'],True),
        ('a table in the elements of a table',nest,[('C',(1,1)),('C',(1,4)),('C',(2,1)),('C',(3,5)),('K',(1,)),('K',(2,)),('E',(1,)),('E',(2,)),('H',())]+red,['M'],False),
        ('the same, no order in some statements',nest,[('C',(1,1)),('C',(1,4)),('C',(2,1)),('K',(1,)),('K',(2,)),('E',(2,)),('H',())]+red,['M'],True)]:
        t0=time.time(); wr,lo,mo,ed,xt,ex=flows(n,rec,refs,counts,free,1)
        print(f'{what}: {n} flows, seed 1: a run shows an edge which is missing, in own storage or as GLOBAL: {wr}'+('' if free else f'; against each way on its own ({ed} edges): lost in {lo}, too much in {mo} flows ({xt} edges)'),f'[{time.time()-t0:.0f} s]')
        if ex: print('   first:',ex)
