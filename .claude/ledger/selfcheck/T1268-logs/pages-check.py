import json,sys,re
OFF=dict(IBM=28,ILE=32,IMS=26,RM=16,FCD=23,FUJ=25,HPE=0,H60=0,DLI=18,ILE7=22,GC=5)
_c={}
def load(k): return _c.setdefault(k,json.load(open(f'/home/demo/.cobaltite/scratch-moved/T1268/txt/{k}.json')))
VER={'vc11ja':'V11','vc12':'V12','se4':'V4','j11':'enterprise-developer-11.0-ja','':'enterprise-developer-2.1-en','7':'enterprise-developer-7.0-en','11':'enterprise-developer-11.0-en','12':'enterprise-developer-12.0-en','11ja':'enterprise-developer-11.0-ja','hp':'cobol-for-unix-hp-mpeix-5.0','se':'server-express-4.0-sp2'}
def page(ref):
    k,p=ref.split(':',1)
    if k.startswith('MF'):
        d=load(VER[k[2:]]); q=p if p in d else 'HRLHLHPDF'+p
        return re.sub(r'\s+',' ',d[q][1]) if q in d else None
    d=load(k)
    if k=='ACU':
        t=[v[1] for v in d.values() if v[0]==p and len(v[1])>200]
        return '\n'.join(t) or None
    i=str(int(p)+OFF[k]); return d[i][1] if i in d else None
def has(ref,rx):
    t=page(ref); return None if t is None else bool(re.search(rx,t))
if __name__=='__main__':
    for r in sys.argv[1:]:
        t=page(r) or 'NONE'; print('#####',r); print('\n'.join(re.sub(r'\s{3,}','   ',x.rstrip()) for x in t.split('\n') if x.strip())[:4500])
import re,sys; sys.path.insert(0,'/home/demo/.cobaltite/scratch-moved/T1268'); from pg import page
ok=bad=im=ou=0
for l in open(sys.argv[1]):
    if ' | ' not in l: continue
    n,r=l.rstrip('\n').split(' | ',1)
    for x in r.split(' ;; '):
        if x.startswith('IMG'): im+=1; continue
        if x.startswith('ours'): ou+=1; continue
        ref,rx=x.split('~',1); t=page(ref)
        if t and re.search(rx,re.sub(r'\s+',' ',t)): ok+=1; print('found',n[:30],ref,'|',rx)
        else: bad+=1; print('MISS' if t else 'NO PAGE',n[:30],ref,'|',rx)
print(ok,'phrases found in the text of their page,',bad,'not,',im,'read in a picture,',ou,'ours')
