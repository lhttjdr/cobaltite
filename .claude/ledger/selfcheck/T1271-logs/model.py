# python3 -I selfcheck/T1271-logs/model.py [flows]: the rule of design/dataflow.md "An item which the count moves", as a model; no product code.
#   analysis   the bits of the design: for each write one plane "there" and one plane for each count "changed since"
#   abstract   the same questions asked of each way on its own, with the set of the counts changed since (what bits can know at best)
#   run        the program executed with bytes and values of the counts, along random ways: where each byte read comes from
import random, itertools, sys, time, re, os
RUNS=60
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
            # a group which moves with a table in it which an item outside counts: only what is before that table
            return True if not s.varies(w) or w[0] in s.r.full else s.before(e[0],w[0]) if s.c(w) else s.room(e)[1]<=s.room(w)[0]+s.least(w)
        if s.c(w): return False
        a=s.room(e); b=s.room(w); return b[0]<=a[0] and a[1]<=b[0]+s.least(w)
    def before(s,a,w): # a stands before each counted table in w, and has none in it
        order=list(s.r.i); inside=[x for x in order if s.r.inside(x,w) and s.r.i[x]['occ'] and s.r.i[x]['occ'][2]]
        end=max(order.index(x) for x in order if s.r.inside(x,a))
        return all(end<order.index(t) for t in inside)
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
    # 'V': it can still be seen by its own name: no later sure write of the same item, or of one around it, since a count of it changed last
    start=[False]
    empty=lambda:{'+':set(),'V':set(),'cov':None,**{c:set() for c in cs}}
    join=lambda l:{p:set().union(*[q[p] for q in l]) if l else set() for p in ['+','V',*cs]}|{'cov':set.intersection(*[q['cov'] for q in l if q['cov'] is not None]) if l and any(q['cov'] is not None for q in l) and not start[0] else set()}
    # `cov`: at a node, for each item which is read and each count: on every way the item was surely written whole, and the count has not changed since
    seenrefs={o[1] for st in prog for o in norm(st)[1] if o[0] in('r','once')}; full={(q,c) for q in seenrefs for c in cs}; cov=[None]*n
    def chg(s,c):
        s['cov']={(q,d) for q,d in s['cov'] if d!=c}
        s[c]|=s['+']; s['V']|={e for e in s['+'] if c in rule.c(ident[e])}
    def write(s,d,ref):
        C=rule.c(ref)
        for e in list(s['+']):
            if rule.ends(ref,ident[e]) and not any(e in s[c] for c in C) and not C&anywhere:
                for p in ['+','V',*cs]: s[p].discard(e)
            elif rule.ends(ref,ident[e]) and ref[0]!='=' and ident[e][0]!='=' and not C&anywhere: s['V'].discard(e)
        if not shared: s['cov']|={(q,c) for q in seenrefs if rule.ends(ref,q) for c in cs}
        for c in anywhere: s[c].add(d)
        s['+'].add(d); s['V'].add(d) # what it wrote in an earlier round stays with its planes, unless it has just ended it itself
    reads=[]
    def look(s,x,ref,own=()):
        for e in s['+']:
            i=ident[e]
            if e in own and rule.share(i,ref): continue
            if e not in s['V'] and i[0]!='=' and ref[0]!='=' and rule.r.inside(ref[0],i[0]) and tuple(ref[1][:len(i[1])])==tuple(i[1]) and None not in i[1]: continue
            C=rule.c(ident[e])|rule.c(ref)
            if rule.still(ident[e],ref) or any(e in s[c] for c in C) and not all((ref,c) in s['cov'] for c in C) and rule.moved(ident[e],ref): reads.append((x,ref,e[0]))
    def step(x,i,see=False):
        s={p:set(v) if v is not None else None for p,v in i.items()}; free,ops=norm(prog[x])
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
            else: [s[p].add(d) for p in ['+','V',*anywhere]]
        for c in ch: chg(s,c)
        if see:
            t={p:s[p]|i[p] if p!='cov' else set(s[p]&i[p]) for p in s}
            for c in ch: chg(t,c)
            for o in ops:
                if o[0]=='r': look(t,x,o[1],{d for d,_ in ws if d not in i['+']})
        return s
    def ins(x): start[0]=x==0 or not pred[x]; return [out[p] for p in pred[x]]
    out=[empty() for _ in range(n)]; todo=set(range(n)); steps=0
    while todo:
        x=min(todo); todo.discard(x); steps+=1; new=step(x,join(ins(x)))
        if new!=out[x]: out[x]=new; todo|=set(succ[x])
    for x in range(n): step(x,join(ins(x)),True)
    return set(reads)
def abstract(rule,prog,succ):
    """Each way on its own, for each write and each item which is read: the counts changed since; can the write still be seen by its own name;
    the counts which have not changed since the item was last written whole. For statements in order only."""
    ident={(x,k):o[1] for x,st in enumerate(prog) for k,o in enumerate(norm(st)[1]) if o[0]=='w'}; got=set(); cs=frozenset(rule.r.counts)
    own=lambda e,r:e[0]!='=' and r[0]!='=' and rule.r.inside(r[0],e[0]) and tuple(r[1][:len(e[1])])==tuple(e[1]) and None not in e[1]
    for q in {o[1] for st in prog for o in norm(st)[1] if o[0] in('r','once')}:
        for (x0,k0),ref in ident.items():
            C=rule.c(ref)|rule.c(q); share=rule.still(ref,q); moved=rule.moved(ref,q); mine=own(ref,q)
            if not share and not moved: continue
            sees=lambda ch,v,cov:(v or not mine) and (share or ch&C and moved and not C<=cov)
            seen=set(); todo=[(x0,k0+1,frozenset(),True,cs if rule.ends(ref,q) else frozenset())]
            while todo:
                x,k,ch,v,cov=todo.pop()
                if (x,k,ch,v,cov) in seen: continue
                seen.add((x,k,ch,v,cov)); ops=norm(prog[x])[1]
                if k==0 and sees(ch,v,cov): got|={(x,q,x0) for o in ops if o==('once',q)}
                if k>=len(ops): todo+=[(s,0,ch,v,cov) for s in succ[x]]; continue
                o=ops[k]
                if o[0]=='chg': ch=ch|{o[1]}; v=v or o[1] in rule.c(ref); cov=cov-{o[1]}
                if o==('r',q) and sees(ch,v,cov): got.add((x,q,x0))
                if o[0]=='w':
                    if rule.ends(o[1],q): cov=cs
                    if rule.ends(o[1],ref):
                        if not ch&rule.c(o[1]): continue
                        if o[1][0]!='=' and ref[0]!='=': v=False
                todo.append((x,k+1,ch,v,cov))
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
        fresh=set()
        for o in ops:
            if o[0]=='chg': v[o[1]]=rng.randint(*rec.lim[o[1]])
            elif o[0] in 'wr':
                b=where(o[1])
                if not b: return got # a subscript outside of the table: the program is wrong, and what it does then is told by no page
                if o[0]=='w' and o[1][0] in rec.full: b=(b[0],b[0]+max(rec.total(o[1][0],y) for y in rec.all))
                for i in range(*(b or (0,0))):
                    if o[0]=='w': mem[i]=x; fresh.add(i)
                    elif i in mem and not (free and mem[i]==x and i in fresh): got.add((x,o[1],mem[i]))
        if not succ[x]: break
        x=rng.choice(succ[x])
    return got
flat=lambda tail,t2=False,full=():Rec(('G',0,None,[('A',1,None,[]),('T',1,(2,5,'N'),[]),('TAIL',tail,None,[]),*([('T2',1,(1,3,'M'),[])] if t2 else []),('TAIL2',2,None,[])]),full)
group=Rec(('G',0,None,[('T',1,(2,5,'N'),[]),('TG',0,None,[('B',1,None,[]),('T2',1,(1,3,'M'),[])])])); T2=lambda k:('T2',(k,)); TG=('TG',()); B=('B',())
nest=Rec(('H',0,None,[('E',0,(3,3,None),[('C',1,(1,5,'M'),[]),('K',2,None,[])])]))
nested=Rec(('G',0,None,[('A',1,None,[]),('U',0,(2,5,'N'),[('T',1,(1,3,'M'),[])]),('TAIL',1,None,[])])); T11=('T',(1,1))
redef=Rec(('G',0,None,[('A',1,None,[]),('B',4,None,[]),('U',0,(2,5,'N'),[('T',3,None,[])]),('TAIL',1,None,[])]))
longredef=Rec(('G',0,None,[('A',1,None,[]),('R',9,None,[]),('U',0,(2,5,'N'),[('T',3,None,[])]),('TAIL',1,None,[])]))
A,TL,TL2,G=('A',()),('TAIL',()),('TAIL2',()),('G',()); T=lambda k:('T',(k,)); line=lambda n:[[i+1] for i in range(n-1)]+[[]]
w=lambda r:[('w',r)]; r=lambda x:[('r',x)]; N=[('chg','N')]; M=[('chg','M')]; o=[]
# rows, which program of the row, record, statements, ways (None: one after the other). What is expected is only in the table
ROWS=[
('993 994 1007',0,flat(2),[N,w(T(1)),w(T(3)),w(T(4)),N,r(TL)],None),
('995',0,flat(2),[N,w(TL),N,r(T(3)),r(T(1)),r(A)],None),
('996',0,flat(3),[N,w(TL),N,w(TL),N,r(TL)],None),
('997',0,flat(2),[N,w(TL),w(TL),r(TL),N,r(TL)],None),
('998',0,flat(2),[w(T(3)),w(TL),w(TL),r(TL),r(T(3))],None),
('1000',0,flat(2),[N,w(TL2),N,r(TL)],None),
('1001',0,flat(2),[N,w(('T',(None,))),r(TL),N,o],[[1],[2],[3],[1,4],[]]),
('1002',0,flat(2,False,['G']),[N,w(T(3)),w(TL),['any',('w',G),('chg','N')],r(TL)],None),
('1003 1005 1062',0,flat(2),[w(T(3)),N,r(TL)],None),
('1006',0,nest,[M,w(('C',(1,4))),M,r(('K',(1,))),M,r(('C',(2,1)))],None),
('1008',0,flat(1),[N,w(T(3)),[('chg','N'),('r',TL),('w',TL)]],None),
('1009',0,flat(2),[r(TL),w(T(3)),N],[[1],[2],[0]]),
('1010',0,flat(2),[N,w(TL),N,w(TL),r(G)],None),
('1028',0,flat(1),[N,[('w',TL),('chg','N')],r(T(3))],None),
('1035',0,flat(1),[N,[('chg','N'),('w',TL)],r(T(3))],None),
('1036 1037 1038',0,flat(1),[N,['any',('w',TL),('chg','N')],r(T(3))],None),
('1039',0,flat(1),[N,[('w',TL),('chg','N')],r(T(3))],None),
('1040',0,flat(1),[N,w(T(3)),[('r',TL),('w',TL),('chg','N')]],None),
('1029',0,flat(1,True),[N,w(TL),M,w(TL),r(TL)],None),
('1029',1,flat(1,True),[N,w(TL2),M,w(TL2),M,r(TL2)],None),
('1030',0,flat(1),[N,w(T(3)),w(TL),[('once',TL),('chg','N')]],None),
('1042',0,flat(1),[N,w(TL2),w(TL),o,['any',('r',TL),('chg','N')]],None),
('1043',0,flat(1),[N,['any',('w',TL),('chg','N')],r(T(3))],None),
('1044',0,flat(1),[N,w(TL2),['any',('r',TL),('w',TL),('chg','N')]],None),
('1045',0,flat(1),[N,w(T(3)),['any',('r',TL),('chg','N')]],None),
('1046',0,flat(1),[N,w(T(3)),['any',('r',TL),('chg','N')]],None),
('1047',0,flat(1),[N,o,w(T(3)),['any',('r',TL),('chg','N')]],None),
('1048',0,flat(1),[N,w(T(3)),o,['any',('r',TL),('chg','N')]],None),
('1049',0,flat(1),[N,w(T(3)),[('once',TL),('chg','N')]],None),
('1055',0,flat(1),[N,w(T(3)),w(TL),[('chg','N'),('r',TL)]],None),
('1057',0,flat(1),[N,w(T(3)),w(TL),[('chg','N'),('r',TL)]],None),
('1056',0,flat(1),[N,w(T(3)),['any',('once',TL2),('r',TL),('chg','N')]],None),
('1055',1,flat(1),[N,w(T(3)),w(TL),[('r',TL),('chg','N')]],None),
('1058',0,flat(2),[r(TL),N,w(T(3)),N],[[1],[2],[3],[0]]),
('1059',0,Rec(('G',0,None,[('R1',0,None,[('A',1,None,[]),('T',1,(2,5,'N'),[])]),('TAIL',2,None,[]),('TAIL2',2,None,[])])),[N,w(('R1',())),N,r(TL),r(A),w(TL),r(TL)],None),
('1063',0,flat(2),[N,w(TL),['any',('chg','N'),('w',TL)],N,r(T(3))],None),
('1060',0,flat(2),[o,N,w(TL),w(TL),r(TL),o],[[1],[2],[3],[4],[1,5],[]]),
('1061',0,flat(2),[o,w(('T',(None,))),r(TL),N,o],[[1],[2],[3],[1,4],[]]),
('1068',0,flat(3),[N,w(TL),N,w(TL),r(TL)],None),
('1068',2,group,[w(T2(3)),M,w(TG),M,r(T2(3)),r(B)],None),
('1069',0,nest,[w(('C',(2,1))),r(('=',3,4,'P2'))],None),
('1072',0,nest,[w(('=',7,8,'P7')),w(('C',(2,1))),r(('=',7,8,'P7'))],None),
('1073',0,nested,[w(A),N,r(TL)],None),
('1074',0,nested,[w(T11),N,r(TL)],None),
('1075',0,redef,[w(A),N,r(TL)],None), # 1076 stays ANYWHERE and is not modeled
('1077',0,longredef,[w(('R',())),N,r(TL)],None),
]
SHARED=[ # GLOBAL and EXTERNAL
('1071',1,flat(2),[o,w(T(3)),N,r(TL)],None),
('1004 1071',0,flat(2),[w(T(3)),N,r(TL)],None),
('1070',0,flat(1),[r(TL),w(T(3)),N],[[1],[2],[0]]),
('1041',0,flat(1),[N,[('w',TL),('chg','N')],r(T(3))],None),
('1041',1,flat(1,True),[N,w(TL),M,w(TL),r(TL)],None),
('1041',2,flat(1,True),[w(TL),M,w(TL),r(TL)],None),
('1041',4,group,[w(T2(3)),M,w(TG),M,r(T2(3)),r(B)],None),
('1041',3,flat(1),[N,w(T(3)),w(TL),[('once',TL),('chg','N')]],None),
]
def cells(path):
    """The column "expected" of the rows: [(statement, item, writes)] of each `reach`; a part for each program, in order, between `; second: `."""
    out={}
    for l in open(path,encoding='utf8'):
        c=l.split('\t')
        if not re.match(r'DFL-\d+$',c[0]): continue
        out[c[0]]=[[(int(a),b,{int(x) for x in w.split(',') if x}) for a,b,w in re.findall(r'reach (\d+):([\w.]+)<([\d,]*)',part)] for part in c[2].split('second: ')]
    return out
SECTION={*range(993,1012),*range(1028,1032),*range(1035,1050),*range(1055,1064),*range(1068,1078)}
def rows(path):
    bad=n=0; want=cells(path)
    for ids,part,rec,prog,succ,sh in [(*x,False) for x in ROWS]+[(*x,True) for x in SHARED]:
        succ=succ or line(len(prog)); got=analysis(Rule(rec),prog,succ,sh)
        for row in ids.split():
            exp=want['DFL-'+row]; exp=exp[part] if part<len(exp) else []; n+=1
            if not exp: bad+=1; print(f'DFL-{row}: the cell has no reach for this program WRONG')
            name=lambda q:q[3] if q[0]=='=' and len(q)>3 else q[0]
            asked={(x+1,name(o[1])) for x,st in enumerate(prog) for o in norm(st)[1] if o[0] in('r','once')}
            for x,item,w in exp:
                item=item.split('.')[-1]; has={e+1 for y,q,e in got if (y+1,name(q))==(x,item)}; ok=has==w and (x,item) in asked; bad+=not ok
                print(f"DFL-{row}{' GLOBAL' if sh else ''}: statement {x} reads {item}: {sorted(has)}, the table {sorted(w)} {'ok' if ok else 'WRONG'}")
            left=asked-{(x,b.split('.')[-1]) for x,b,_ in exp}
            if left: bad+=1; print(f'DFL-{row}: reads which the cell does not have: {sorted(left)} WRONG')
    done={'DFL-'+r for x in ROWS+SHARED for r in x[0].split()}
    print('Rows of the section without a program here:',' '.join(r for r in sorted(want,key=lambda r:int(r[4:])) if int(r[4:]) in SECTION and r not in done))
    print(f'{n} programs of rows, {bad} wrong')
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
        ran=set().union(*[run(rec,prog,succ,rng) for _ in range(RUNS)]); glob=analysis(rule,prog,succ,True)
        if ran-got or ran-glob or got-glob: wrong+=1; ex=ex or (prog,succ,sorted(ran-got,key=str)[:2])
        if not free:
            t=abstract(rule,prog,succ); lost+=bool(t-got); more+=bool(got-t); edges+=len(t); extra+=len(got-t)
    return wrong,lost,more,edges,extra,ex
if __name__=='__main__':
    rows(os.path.expanduser('~/Workspaces/koopa-rs-t1187-graph/design/cases/dataflow.tsv')); n=int(sys.argv[1]) if len(sys.argv)>1 else 4000
    red=[('=',0,14),('=',3,4),('=',5,7)]
    for what,rec,refs,counts,free in [
        ('one count, statements in order',flat(2),[A,T(1),T(3),T(4),('T',(None,)),TL,TL2,G]+red,['N'],False),
        ('one count, no order in some statements',flat(2),[A,T(1),T(3),T(4),('T',(None,)),TL,TL2,G]+red,['N'],True),
        ('one count which is in the group',flat(2,False,['G']),[A,T(1),T(3),T(4),TL,TL2,G]+red,['N'],True),
        ('two counts, statements in order',flat(2,True),[A,T(1),T(3),TL,('T2',(1,)),('T2',(3,)),TL2,G]+red,['N','M'],False),
        ('two counts, no order in some statements',flat(2,True),[A,T(1),T(3),TL,('T2',(1,)),('T2',(3,)),TL2,G]+red,['N','M'],True),
        ('a group which moves, with a counted table in it',group,[T(1),T(3),('T',(None,)),TG,B,T2(1),T2(3),('T2',(None,)),G]+red,['N','M'],False),
        ('the same, no order in some statements',group,[T(1),T(3),TG,B,T2(1),T2(3),G]+red,['N','M'],True),
        ('a table in the elements of a table',nest,[('C',(1,1)),('C',(1,4)),('C',(2,1)),('C',(3,5)),('K',(1,)),('K',(2,)),('E',(1,)),('E',(2,)),('H',())]+red,['M'],False),
        ('the same, no order in some statements',nest,[('C',(1,1)),('C',(1,4)),('C',(2,1)),('K',(1,)),('K',(2,)),('E',(2,)),('H',())]+red,['M'],True),
        ('nested ODO tables, statements in order',nested,[A,TL,T11,('T',(1,3)),('U',(1,)),('U',(3,))]+red,['N','M'],False),
        ('the same, no order in some statements',nested,[A,TL,T11,('T',(1,3)),('U',(1,)),('U',(3,))]+red,['N','M'],True)]:
        t0=time.time(); wr,lo,mo,ed,xt,ex=flows(n,rec,refs,counts,free,1)
        print(f'{what}: {n} flows, seed 1: a run shows an edge which is missing, in own storage or as GLOBAL: {wr}'+('' if free else f'; against each way on its own ({ed} edges): lost in {lo}, too much in {mo} flows ({xt} edges)'),f'[{time.time()-t0:.0f} s]')
        if ex: print('   first:',ex)
