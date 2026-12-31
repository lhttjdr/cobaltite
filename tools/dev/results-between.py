#!/usr/bin/env python3
"""results-between.py <log of the full test before> <log of this one>

Which programs `run` gives another result between two full tests (~/.cobaltite/logs/pm-*): by dialect, kind of change and test.
0->0 with other output and 0->refused are read one by one before a push; the lines Changed-results say why.
"""
import sys,re,glob
from collections import Counter,defaultdict
def lst(L):
    p=glob.glob(L+'/m*/run-results.tsv')[0]; d={}
    for l in open(p,errors='replace'):
        if l[0]=='#': continue
        c=l.rstrip('\n').split('\t'); d[c[0]]=c[1]
    return d
def changed(L):
    d={}
    for p in glob.glob(L+'/m*/raw/three_ways-*.log'):
        for l in open(p,errors='replace'):
            if l.startswith('changed\t'):
                c=l.rstrip('\n').split('\t'); d[(c[1],c[2])]=(c[3],c[4],c[5])
    return d
a,n=lst(sys.argv[1]),lst(sys.argv[2])
c=[k for k in n if k in a and a[k]!=n[k]]
kind=lambda x: x.split()[0]
print('programs by hash: 305',len(a),'306',len(n),'same program, other result',len(c))
print(Counter((kind(a[k]),kind(n[k])) for k in c).most_common(12))
ca,cn=changed(sys.argv[1]),changed(sys.argv[2])
new={k:v for k,v in cn.items() if ca.get(k,(0,0,None))[2]!=v[2]}
print('changed against the list: 305',len(ca),'306',len(cn),'other than at 305',len(new))
g=defaultdict(int)
for (p,d),v in new.items():
    base=re.sub(r'#.*','',p); place='generated '+' '.join(base.split('::')[1].split()[1:2]) if base.startswith('generated') else base
    g[(d.split(':')[0],kind(v[1])+'->'+kind(v[2]),place)]+=1
for k,v in sorted(g.items(),key=lambda x:(x[0][1],x[0][0],-x[1])): print(v,*k,sep=' | ')
print('PARTS',Counter((kind(v[1])+'->'+kind(v[2]),v[0]) for v in new.values()).most_common(20))
print('RUNS NOW',Counter((re.sub(r'#.*','',p).split('::')[0].split('/')[-1],d.split(':')[0]) for (p,d),v in new.items() if kind(v[1])=='refused' and kind(v[2])!='refused').most_common(20))
print('REFUSED WORDS',Counter((('generated' if p.startswith('generated') else re.sub(r'#.*','',p).split('::')[0].split('/')[-1]),d.split(':')[0]) for (p,d),v in new.items() if kind(v[1])=='refused' and kind(v[2])=='refused').most_common(20))
