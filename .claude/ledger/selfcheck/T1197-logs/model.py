# A throwaway model of the rules of design/screens.md for text fields of one line: does a row give the same by every reading?
import re,sys,copy,itertools,os
import cases
E=['behind','last','next']; U=['start','stay','entry']
class S:
    def __init__(s,fields,prompt,skips,e,u,at):
        s.f=[list(x) for x in fields]; s.p=prompt; s.k=skips; s.e=e; s.u=u; s.at=at; s.c=0; s.pos=0; s.ended=False; s.bell=0; s.snap()
    def snap(s): s.o=(list(s.f[s.c]),s.pos)
    def cur(s): return min(s.pos,len(s.f[s.c])-1)
    def lim(s,i):
        z=len(s.f[i]); n=len(''.join(s.f[i]).rstrip())
        if not s.p[i] or n==z: return z-1
        return n if s.e=='behind' else max(n-1,0)
    def go(s,i,pos):
        same=i==s.c; s.c=i; s.pos=pos
        if not same: s.snap()
    def key(s,k):
        F=s.f[s.c]; last=len(s.f)-1
        if len(k)==1:
            F[s.cur()]=k; s.pos=s.cur()+1
            if s.pos==len(F) and s.k and s.c<last: s.go(s.c+1,0)
        elif k=='Tab': s.go(s.c+1,0) if s.c<last else s.go(s.c,s.lim(s.c))
        elif k=='BackTab':
            if s.cur()>0: s.pos=0
            elif s.c>0: s.go(s.c-1,0)
        elif k=='Left':
            if s.cur()>0: s.pos=s.cur()-1
            elif s.c>0: s.go(s.c-1,s.lim(s.c-1))
        elif k=='Right':
            if s.cur()<s.lim(s.c): s.pos=s.cur()+1
            elif s.c<last: s.go(s.c+1,0)
        elif k in('Up','Down'):
            t=s.at[s.c]+s.cur(); d=80 if k=='Down' else -80; t+=d
            while 0<=t<2000:
                i=next((i for i,a in enumerate(s.at) if a<=t<a+len(s.f[i])),None)
                if i is not None: s.go(i,min(t-s.at[i],s.lim(i))); break
                t+=d
        elif k=='Home': s.go(0,0)
        elif k=='End':
            L=s.lim(s.c); z=len(F)
            if s.e=='next' and s.p[s.c] and L<z-1: 
                if s.c<last: s.go(s.c+1,0)
            elif s.cur()==L: s.go(last,0)
            else: s.pos=L
        elif k=='Undo':
            p=s.cur(); s.f[s.c]=list(s.o[0]); s.pos={'start':0,'stay':p,'entry':s.o[1]}[s.u]
        elif k=='ClearToEnd': F[s.cur():]=' '*(len(F)-s.cur())
        elif k=='ClearField': F[:]=' '*len(F); s.pos=0
        elif k=='Backspace': raise SystemExit('no')
frames={'X':(['']*1,[0],0,[0]),'Xv':(['vwxyz'],[0],0,[0]),'Xvn':(['vwxyz'],[0],0,[0]),'Xp':([''],[1],0,[0]),'Xpc':([''],[1],0,[0]),'Xps':([''],[0],0,[0]),'Xms':([''],[1],0,[0]),
'T':(['',''],[0,0],1,[0,80]),'Tp':(['',''],[1,1],1,[0,80]),'Tside':(['',''],[0,0],1,[0,119]),'Tgap':(['',''],[0,0],1,[0,320]),'Tthree':(['','',''],[0]*3,1,[0,119,160]),
'S':(['',''],[1,1],0,[0,80]),'Sn':(['',''],[1,1],0,[0,80]),'Sauto':(['',''],[1,1],1,[0,80]),'Ssec':(['',''],[0,1],0,[0,80]),'Snopr':(['',''],[0,1],0,[0,80]),'Sv':(['','pqrs'],[1,1],0,[0,80]),'Svn':(['','pq'],[1,1],0,[0,80]),
'Sn3':(['','',''],[1]*3,0,[0,80,160]),'Sone':([''],[1],0,[0]),'Sord':(['',''],[1,1],0,[160,0])}
bad=n=0
for l in open(os.path.dirname(os.path.abspath(__file__))+'/cases.txt'):
    if l[0]=='#' or not l.strip(): continue
    fr,num,keys,exp,sit,tag=l.rstrip('\n').split('|')
    if fr not in frames or re.search(r'Backspace|Insert|F3',keys): continue
    v,p,k,at=frames[fr]; ks=re.findall(r'\{(\w+)\}|(.)',keys); names=['X'] if fr[0]=='X' else ['A','B','D']; res=set(); ends=set()
    for e,u in itertools.product(E,U):
        s=S([x.ljust(5) for x in v],p,k,e,u,at)
        for a,b in ks: s.key(a or b)
        t=s.at[s.c]+s.cur(); res.add(tuple(''.join(x).rstrip() for x in s.f)); ends.add((s.c,f'{t//80+1:02}{t%80+1:02}'))
    n+=1
    if exp.startswith('POINT'): good=len(res)>1
    else:
        w=dict(x.split('=',1) for x in exp.split(';')); good=len(res)==1 and all(dict(zip(names,next(iter(res)))).get(a,b)==b for a,b in w.items() if a!='C') and ('C' not in w or {x[1] for x in ends}=={w['C']})
    bad+=not good
    print(f'{int(num):03} {"ok " if good else "BAD"} {fr:6} {keys:34} {exp:34} contents {sorted(res)} ends {sorted(ends)}')
print(n,'rows,',bad,'against the table')
