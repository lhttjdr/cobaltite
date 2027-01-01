import json,sys,re
E=json.load(open('sweep.json'))
def rd(f):
    o={}
    for l in open(f,errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)==3 and p[0] in E: o[p[0]]=o.get(p[0],{})|{p[1]:re.sub(r'\S*/([\w]+)\.cbl:\d+:\d+: ','',p[2])}
    return o
b,n=rd('swbase.log'),rd('swopen.log')
for pr in dict.fromkeys(v[0] for v in E.values()):
    print('####',pr)
    ks=[k for k in E if E[k][0]==pr]
    ref={w:n[ks[0]].get(w) for w in('run','compiled')}
    for k in ks:
        w=E[k][1]; line=[]
        for tag,o in(('base',b),('open',n)):
            r=o[k]
            s=r.get('run','')[:95]
            if r.get('compiled')!=r.get('run'): s+=' COMP:'+r.get('compiled','')[:80]
            line.append(tag+': '+s)
        same=b[k]==n[k]
        java=n[k].get('java','')[:60]; jd='' if java==n[k].get('run','')[:60] else ' JAVA:'+java
        ch=b[k].get('check',''); ch2=n[k].get('check','')
        print(f"  {w[:34]:34} "+(line[1] if same else ' || '.join(line))+jd+(f' CHECK {ch}->{ch2}' if ch!=ch2 else (f' check {ch2}' if ch2 else '')))
