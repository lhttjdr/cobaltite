#!/usr/bin/env python3
"""burn.py - all tasks and closed tasks over time, from the ledger's git history: burn.svg, burn.tsv, and the figures of the last 24 hours.
The gap between the lines is the open work. Run anywhere; reads branch main."""
import subprocess,collections,datetime as D,os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
def git(*a): return subprocess.run(['git',*a],capture_output=True,text=True,stdin=subprocess.DEVNULL).stdout
def count(ref):
    n=collections.Counter()
    a=['grep','-h','-E','^state:']+([ref] if ref else [])+['--','tasks']
    for l in git(*a).splitlines(): n[l.split(':',1)[1].split()[0] if l.split(':',1)[1].split() else '?']+=1
    t=sum(n.values()); return t,n['merged']+n['dropped']+n['done'],n['running']+n['review']+n['doing']+n['blocked']
old={}
if os.path.exists('burn.tsv'):
    for l in open('burn.tsv').read().splitlines()[1:]:
        c=l.split('\t'); old[c[0]]=tuple(map(int,c[1:]))
W={}
for l in git('log','main','--since=2026-12-22','--format=%h %ad','--date=format:%Y-%m-%d %H','--','tasks').splitlines():
    h,d=l.split(' ',1); W.setdefault(d,h)
now=D.datetime.now(); S=[]
for d in sorted(W):
    cur=d==max(W)
    S.append((D.datetime.strptime(d,'%Y-%m-%d %H'),*(old[d] if d in old and not cur else count(W[d]))))
open('burn.tsv','w').write('hour\ttotal\tclosed\tin work\n'+''.join(f'{t:%Y-%m-%d %H}\t{a}\t{b}\t{c}\n' for t,a,b,c in S))
S.append((now,*count('')))
w,h,L,R,T,B=900,420,52,150,54,34
t0,t1=S[0][0],S[-1][0]; top=(max(s[1] for s in S)//200+1)*200
x=lambda t:L+(w-L-R)*((t-t0)/(t1-t0)); y=lambda v:h-B-(h-T-B)*v/top
def path(k):
    p=f'M{x(S[0][0]):.1f},{y(S[0][k]):.1f}'
    for s in S[1:]: p+=f'H{x(s[0]):.1f}V{y(s[k]):.1f}'
    return p
q=S[::-1]; rev=f'L{x(q[0][0]):.1f},{y(q[0][2]):.1f}'+''.join(f'V{y(n[2]):.1f}H{x(n[0]):.1f}' for n in q[1:])
o=[f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" font-family="Noto Sans CJK SC,Noto Sans CJK JP,sans-serif" font-size="12"><rect width="{w}" height="{h}" fill="#fcfcfb"/>']
last=S[-1]
o.append(f'<text x="{L}" y="22" font-size="16" font-weight="600" fill="#0b0b0b">任务总数与已完成数（两线之间是积压：{last[1]-last[2]} 个）</text>')
o.append(f'<text x="{L}" y="40" fill="#52514e">来自账本的提交历史，截至 {now:%m-%d %H:%M}</text>')
for v in range(0,top+1,200): o.append(f'<path d="M{L},{y(v):.1f}H{w-R}" stroke="#e1e0d9"/><text x="{L-8}" y="{y(v)+4:.1f}" text-anchor="end" fill="#898781">{v}</text>')
d=(t0+D.timedelta(days=1)).replace(hour=0)
while d<t1: o.append(f'<text x="{x(d):.1f}" y="{h-12}" text-anchor="middle" fill="#898781">{d:%m-%d}</text>'); d+=D.timedelta(days=1)
o.append(f'<path d="{path(1)}{rev}Z" fill="#e1e0d9" opacity=".45"/>')
for k,c,n in((1,'#257de0','总数'),(2,'#00b894','已完成')):
    o.append(f'<path d="{path(k)}" fill="none" stroke="{c}" stroke-width="2"/><circle cx="{x(t1):.1f}" cy="{y(last[k]):.1f}" r="4" fill="{c}" stroke="#fcfcfb" stroke-width="2"/><text x="{x(t1)+12:.1f}" y="{y(last[k])+4:.1f}" fill="#0b0b0b">{n} {last[k]}</text>')
open('burn.svg','w',encoding='utf8').write('\n'.join(o)+'</svg>\n')
def at(t): return [s for s in S if s[0]<=t][-1]
print(f'open {last[1]-last[2]}, in work {last[3]}')
for n in(24,72):
    a=at(now-D.timedelta(hours=n)); print(f'last {n} h: added {last[1]-a[1]}, closed {last[2]-a[2]}, open {last[1]-last[2]-(a[1]-a[2]):+d}')
