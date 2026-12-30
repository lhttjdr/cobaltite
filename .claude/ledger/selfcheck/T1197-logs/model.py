# A throwaway model of the rules of design/screens.md for text fields: contents, cursor and warning of each row.
import re,os
W=80
class S:
    def __init__(s,fields,prompt,skips,at):
        s.f=[list(x) for x in fields]; s.p=prompt; s.k=skips; s.at=at; s.c=0; s.pos=0; s.open=None; s.warn=set(); s.typed=[0]*len(fields); s.snap()
    def cur(s): return min(s.pos,len(s.f[s.c])-1)
    def line(s): return (s.at[s.c]+s.cur())//W
    def snap(s): s.o=(list(s.f[s.c]),s.cur(),s.typed[s.c])
    def n(s,i): return max(len(''.join(s.f[i]).rstrip()),s.typed[i])
    def lim(s,i):
        z=len(s.f[i]); return min(s.n(i),z-1) if s.p[i] else z-1
    def part(s,i): return s.p[i] and 0<s.n(i)<len(s.f[i])
    def key(s,k):
        if s.open and k!='Home': s.warn.add(s.open)
        s.open=None; b=(s.c,s.line()); was=(s.c,s.cur()); s.step(k)
        if k!='Undo' and (s.c,s.line())!=b: s.snap()
        if len(k)>1 and k not in('Undo','ClearToEnd','ClearField','Backspace','Home','BackTab') and s.part(s.c) and s.cur()==s.n(s.c) and (k in('End','Tab') or was!=(s.c,s.cur())): s.open='USC053'
        if s.passed: s.open='USC053'
    def step(s,k):
        s.passed=False; F=s.f[s.c]; z=len(F); last=len(s.f)-1; c=s.cur(); a=s.at[s.c]
        lo=max(0,(a+c)//W*W-a); hi=min(z,((a+c)//W+1)*W-a)
        def go(i,pos): s.c=i; s.pos=pos
        if len(k)==1:
            F[c]=k; s.pos=c+1; s.typed[s.c]=max(s.typed[s.c],s.pos)
            if s.pos==z and s.k and s.c<last: go(s.c+1,0)
        elif k=='Tab': go(s.c+1,0) if s.c<last else go(s.c,s.lim(s.c))
        elif k=='BackTab':
            if c>0: s.pos=0
            elif s.c>0: go(s.c-1,0)
        elif k=='Left':
            if c>0: s.pos=c-1
            elif s.c>0: go(s.c-1,s.lim(s.c-1))
        elif k=='Right':
            if c<s.lim(s.c): s.pos=c+1
            elif s.c<last: go(s.c+1,0)
        elif k in('Up','Down'):
            d=W if k=='Down' else -W; t=a+c+d
            while 0<=t<2000:
                i=next((i for i,x in enumerate(s.at) if x<=t<x+len(s.f[i])),None)
                if i==s.c and t-a>s.lim(i): s.passed=True
                elif i is not None: go(i,min(t-s.at[i],s.lim(i))); return
                t+=d
            s.passed=s.passed and s.cur()!=s.n(s.c)
        elif k=='Home': go(0,0)
        elif k=='End':
            L=s.lim(s.c); e=min(hi-1,L) 
            if s.p[s.c] and s.n(s.c)==0: go(last,0)
            elif c<e: s.pos=e
            elif c!=L: s.pos=L
            elif s.part(s.c): pass
            else: go(last,0)
        elif k=='Undo':
            F[lo:hi]=s.o[0][lo:hi]; s.typed[s.c]=s.o[2]
            s.pos=s.o[1]; s.u=(c!=s.o[1] or s.o[1]!=lo)
        elif k=='ClearToEnd': F[c:hi]=' '*(hi-c); s.typed[s.c]=0; s.pos=c
        elif k=='ClearField': F[lo:hi]=' '*(hi-lo); s.typed[s.c]=0; s.pos=lo
        elif k=='Backspace': s.pos=max(0,(s.pos if s.pos==z else c)-1); F[s.pos]=' '; s.typed[s.c]=0
fr={'X':([''],[0],0,[0]),'Xv':(['vwxyz'],[0],0,[0]),'Xvn':(['vwxyz'],[0],0,[0]),'Xp':([''],[1],0,[0]),'Xpc':([''],[1],0,[0]),'Xps':([''],[0],0,[0]),'Xms':([''],[1],0,[0]),
'T':(['',''],[0,0],1,[0,80]),'Tred':(['',''],[0,0],1,[0,80]),'Tp':(['',''],[1,1],1,[0,80]),'Tside':(['',''],[0,0],1,[0,119]),'Tgap':(['',''],[0,0],1,[0,320]),'Tthree':(['','',''],[0]*3,1,[0,119,160]),
'S':(['',''],[1,1],0,[0,80]),'Sauto':(['',''],[1,1],1,[0,80]),'Ssec':(['',''],[0,1],0,[0,80]),'Snopr':(['',''],[0,1],0,[0,80]),'Sv':(['','pqrs'],[1,1],0,[0,80]),'Svn':(['','pq'],[1,1],0,[0,80]),
'Sn3':(['','',''],[1]*3,0,[0,80,160]),'Sone':([''],[1],0,[0]),'Sord':(['',''],[1,1],0,[160,0]),'M':([' '*170],[0],0,[0]),'Mx':(['x'*170],[0],0,[0]),'M75':(['vwxyzvwxyz'],[0],0,[75]),
'SM':([' '*170,''],[1,1],0,[0,320]),'SMx':([('x'*100).ljust(170),''],[1,1],0,[0,320]),'Su':(['Tokyo     '],[1],0,[0]),'SM1':([' '*170],[1],0,[0]),'Sc1':([''],[1],0,[0]),'Sc2':(['',''],[1,1],0,[0,80])}
fr['Sn']=fr['S']; bad=n=0
for l in open(os.path.dirname(os.path.abspath(__file__))+'/cases.txt'):
    if l[0]=='#' or not l.strip(): continue
    f,num,keys,exp,sit,tag=l.rstrip('\n').split('|')
    if f not in fr or re.search('Insert|F3',keys): continue
    v,p,k,at=fr[f]; s=S([x.ljust(5) for x in v],p,k,at); s.pos=3 if f in('Sc1','Sc2') else 0; s.snap()
    for a,b in re.findall(r'\{(\w+)\}|(.)',keys):
        s.key(a or b)
        if a=='Undo' and s.u: s.open='USC054'
    got={}; names='X' if f[0] in 'XM' else 'ABD'
    for i,x in enumerate(s.f):
        t=''.join(x); got[names[i]]=t.rstrip()
        for q,m in((1,5),(80,1),(81,5),(101,5),(161,5),(170,1)): got[f'{names[i]}{q}']=t[q-1:q-1+m].rstrip()
    t=s.at[s.c]+s.cur(); got['C']=f'{t//W+1:02}{t%W+1:02}'
    w=dict(x.split('=',1) for x in exp.split(';')); want=w.pop('W','')
    ok=all(got[a]==b.rstrip() for a,b in w.items()) and ','.join(sorted(s.warn))==want
    n+=1; bad+=not ok
    print(f'{int(num):03} {"ok " if ok else "BAD"} {f:6} {keys:44} want {exp:44} got { {a:got[a] for a in w} } {sorted(s.warn)}')
print(n,'rows,',bad,'against the table')
