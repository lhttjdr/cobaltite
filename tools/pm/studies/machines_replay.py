"""machines_replay.py [<factor of the cores> [<limit> [<until>]]]: replay of the requests of pool-run.sh of 2026-12-31 from
18:00 on, for DESIGN.md, 6.3: as they were placed, always the emptiest machine, and by the rules. A study, no part of the service.

The figures of the design: machines_replay.py 1 1 1798711593, and with 0.5 and 1.5 as the first word.
Assumed: how many cores a kind of command wants (nothing measured it); a machine which is asked for more than its 32 cores
gives each run less in proportion; all ask at the times they did; one run at a time for each worktree, as pool-run.sh keeps it.
A machine is there from its first run to its last, those which ran at the end from their start. Reads ~/.cobaltite/pm/spool."""
import json,glob,os,re,time,sys,collections
S=os.path.expanduser('~/.cobaltite/pm/spool'); R={}; o={'asked':0,'began':1,'ended':2}
CUT=float(sys.argv[3]) if len(sys.argv)>3 else time.time()
for f in glob.glob(S+'/*.json'):
    r=json.load(open(f)); q=r['request']
    if q not in R or o[r['event']]>o[R[q]['event']]: R[q]=r
t0=time.mktime((2026,12,31,18,0,0,0,0,-1))
F=float(sys.argv[1]) if len(sys.argv)>1 else 1; LIMIT=float(sys.argv[2]) if len(sys.argv)>2 else 1.0
C=32
def weight(c):
    c=c or ''
    if re.search(r'precheck|three_ways|golden=?full|--workspace|it307',c): w=28
    elif re.search(r'oracle|\.sh',c): w=16
    elif re.search(r'cargo (test|build|check|clippy)',c): w=12
    else: w=3
    return min(C,max(1,w*F))
L=sorted((r for r in R.values() if r['began'] and r['ended'] and r['ended']<CUT and r['ended']>t0-3600),key=lambda r:r['began'])
for r in L: r['w']=weight(r['command']); r['prio']=0 if re.search(r'-b30\d',r['worktree']) else 1
M=collections.defaultdict(list)
for r in L: M[r['machine']].append(r)
# the work of each run, as the machine shared itself
peak={}
for m,rs in M.items():
    ev=sorted({r['began'] for r in rs}|{r['ended'] for r in rs}); pk=0
    for r in rs: r['work']=0
    for a,b in zip(ev,ev[1:]):
        on=[r for r in rs if r['began']<=a and r['ended']>=b]; s=sum(r['w'] for r in on); pk=max(pk,s)
        for r in on: r['work']+=(b-a)*r['w']*min(1,C/s)
    peak[m]=pk
for r in L: r['alone']=r['work']/r['w']
life={m:(min(r['began'] for r in rs),max(r['ended'] for r in rs)) for m,rs in M.items()}
for m,b in {'i-01708e42b0b4ba351':'08:20:23','i-04903a733a23e9725':'09:33:40','i-051e9a4f7e9256f68':'09:49:43','i-0642e5c8a49b7d09c':'09:55:55','i-02c723d7a47226ff1':'10:02:30'}.items():
    h,mi,s=map(int,b.split(':')); st=time.mktime((2026,12,31,h+9,mi,s,0,0,-1))+90
    if m in life: life[m]=(min(st,life[m][0]),max(life[m][1],CUT))
def replay(rule):
    todo=sorted(L,key=lambda r:r['asked']); q=[]; run=collections.defaultdict(dict); res={}; t=todo[0]['asked']; i=0; pk=collections.Counter(); busy=set(); decided=collections.Counter()
    while i<len(todo) or q or any(run.values()):
        # begin what the rules let begin
        go=True
        while go:
            go=False
            q.sort(key=lambda r:(r['prio'],r['asked']))
            for r in q:
                if r['worktree'] in busy: continue
                best=None
                for m,(a,b) in life.items():
                    if not a<=t or b-t<r['alone'] : continue
                    s=sum(x['w'] for x,_ in run[m].values()); n=len(run[m])
                    # delivery has a machine of its own: others stay away from one with a delivery on it
                    d=any(x['prio']==0 for x,_ in run[m].values())
                    if rule and s and (s+r['w'])>LIMIT*C*1.25: continue
                    if rule and d and r['prio'] and s: penalty=C
                    else: penalty=0
                    k=(s+penalty,)
                    if best is None or k<best[0]: best=(k,m)
                if best is None and not any(a>t for a,_ in life.values()) and not any(run.values()):
                    m=max(life,key=lambda m:life[m][1]); best=(0,m) # its machine is gone in the replay: the last one takes it
                if best:
                    m=best[1]; run[m][r['request']]=(r,[r['work']]); res[r['request']]=[t,None]; busy.add(r['worktree']); q.remove(r); go=True; pk[m]=max(pk[m],sum(x['w'] for x,_ in run[m].values())); break
        # next event
        nt=todo[i]['asked'] if i<len(todo) else 1e18
        for m in life:
            if life[m][0]>t: nt=min(nt,life[m][0])
        for m,rs in run.items():
            s=sum(r['w'] for r,_ in rs.values())
            for r,w in rs.values(): nt=min(nt,t+w[0]/(r['w']*min(1,C/s)))
        if nt>=1e18: print('stuck',len(q)); break
        dt=max(nt-t,1e-6)
        for m,rs in run.items():
            s=sum(r['w'] for r,_ in rs.values())
            for k,(r,w) in list(rs.items()):
                w[0]-=dt*r['w']*min(1,C/s)
                if w[0]<=1e-3*r['w']: res[k][1]=t+dt; busy.discard(r['worktree']); del rs[k]
        t+=dt
        while i<len(todo) and todo[i]['asked']<=t+1e-9: q.append(todo[i]); i+=1
    return res,pk
def pct(v,p): v=sorted(v); return v[min(len(v)-1,int(p*len(v)))]
def tell(name,res,pk):
    A=[r for r in L if r['asked']>=t0]
    for who,X in (('all',A),('delivery',[r for r in A if not r['prio']])):
        wait=[(res[r['request']][0]-r['asked'])/60 for r in X]; tot=[(res[r['request']][1]-r['asked'])/60 for r in X]; slow=[(res[r['request']][1]-res[r['request']][0])/max(r['alone'],1) for r in X]
        long=[t for t,r in zip(tot,X) if r['alone']>300]
        print(f"{name:9} {who:8} n {len(X)} wait 50/90/max {pct(wait,.5):.1f}/{pct(wait,.9):.1f}/{max(wait):.1f}  asked-to-end 50/90/max {pct(tot,.5):.1f}/{pct(tot,.9):.1f}/{max(tot):.1f} sum {sum(tot):.0f} min  stretched 90 {pct(slow,.9):.1f} max {max(slow):.1f}")
    print('   most cores asked for at once:',{m[-5:]:round(p) for m,p in sorted(pk.items(),key=lambda x:-x[1])})
tell('as it was',{r['request']:[r['began'],r['ended']] for r in L},peak)
for rule in (0,1):
    res,pk=replay(rule); tell('by weight' if rule else 'emptiest',res,pk)
