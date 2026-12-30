exec(open('g.py').read().split("if __name__")[0])
keys=[k for k,_ in stmts()]
C={(r,s):{int(k) if k.isdigit() else k:v for k,v in o.items()} for r,s,o in json.load(open('cobc2.json'))}
0 and print({k:[x for x in v if not isinstance(x,int)] for k,v in C.items() if any(not isinstance(x,int) for x in v)}.__repr__()[:1500])
cut={'default':{'comp'},'mf':set(),'ibm':set(),'mvs':set(),'realia':set(),'acu':{'comp'},'rm':{'comp'},'bs2000':{'comp'},'gcos':{'comp','comp-5'},'xopen':{'comp'}}
def attrs(r):
    s=r[0]=='s' or (r.startswith('binary') and 'unsigned' not in r) or r=='index' or r in('comp-1','comp-2')
    w=r.split()[-1] if ' ' in r and not r.startswith('binary-') else (r if r.startswith(('binary-','index','comp')) else 'display')
    dec='v' in r.split()[0] and r[0] in '9s'; p='pp' in r
    dg=int(re.search(r'9\((\d+)\)',r)[1]) if '9(' in r else 0
    return s,w,dec,p,dg
def ints(h,little,signed): return int.from_bytes(bytes.fromhex(h),'little' if little else 'big',signed=signed)
def val(r,h,std):
    if std=='gcos' and h[-1] in 'CDF' and attrs(r)[1] in('comp','comp-5') and h[:-1].isdigit(): return int(h[:-1])*(-1 if h[-1]=='D' else 1)
    s,w,dec,p,dg=attrs(r)
    if std=='gcos' and w in('comp-1','comp-2','comp-6'): return None
    if w=='comp-1': return round(struct.unpack('<f',bytes.fromhex(h))[0],3) if len(h)==8 else None
    if w=='comp-2': return struct.unpack('<d',bytes.fromhex(h))[0] if len(h)==16 else None
    b=bytes.fromhex(h)
    if w in('comp-5','index') or w.startswith('binary-'): return ints(h,True,s)
    if w in('comp','comp-4','binary','comp-x'): return ints(h,False,s)
    if w=='comp-3': d=h[:-1]; return h if not d.isdigit() else int(d)*(-1 if h[-1]=='D' else 1)
    if w=='comp-6': return int(h) if h.isdigit() else h
    t=b.decode('latin1'); neg=t[-1] in 'pqrstuvwxy'; 
    if neg: t=t[:-1]+chr(ord(t[-1])-64)
    try: return -int(t) if neg else int(t)
    except: return t
AM={'7':7,'D4':7,'DS':-7,'DU7':7,'DU1':1,'DUB':4000000000,'CUB':4000000000,'DL7':7,'D4 0':7,'0 D4':7,'D4 zero':7,'length':7,'byte-length':7,'byte-length item':7,'length of':7,'max':7,'2147483648':2147483648,'4 3':7,'D4 DS':0,'-7':-7}
SM={'7','D4','DS','DU7','DU1','DUB','CUB','D4 0','length','byte-length','byte-length item','length of','4 3','-7'}
def i32(x): x&=0xFFFFFFFF; return x-(1<<32) if x>>31 else x
def cls(w): return 'comp' if w in('comp','comp-4','binary') else w
def predict(r,std,k,bytes_):
    v,o,ph=k; s,w,dec,p,dg=attrs(r); a=AM[o]; sub=v in('subtract','set down','corr sub','compute','giving'); 
    if v in('varying','corr add','set up'): sub=False
    sc=100 if dec else 1; isbin=w in('comp-5','index','comp-x') or w.startswith('binary-') or cls(w)=='comp'
    iscut=cls(w) in cut[std] if cls(w)=='comp' else (w=='comp-5' and 'comp-5' in cut[std])
    one=o in SM and v not in('compute','giving') and not (std in('acu','realia') and o in('4 3','D4 0'))
    if v=='varying' and isbin: iscut=False if 'comp-5' not in cut[std] or cls(w)!='comp-5' else iscut
    bits=isbin and not iscut and one and not dec and not p and ph in('',) or (isbin and not iscut and one and not dec and not p and ph=='not' and cls(w)!='comp')
    if bits:
        x=5+(-i32(a) if sub else i32(a)); x&=(1<<8*bytes_)-1
        if s and x>>(8*bytes_-1): x-=1<<8*bytes_
        return x,'bits'
    x=a
    if one and o in('DUB','CUB') and ph=='' and RULE32(r,std,k,isbin,iscut): x=i32(a)
    y=(5+(-x if sub else x))*sc
    if not s: y=abs(y)
    return y,'abs'
def RULE32(r,std,k,isbin,iscut):
    s,w,dec,p,dg=attrs(r)
    if isbin and iscut: return False
    if w in('comp-3','comp-6') and k[0]=='add' and dg+2*dec>=10: return False
    return True
bad={}; n=0
for (r,std),o in C.items():
    if 'all' in o: continue
    for i,h in o.items():
        if not isinstance(i,int) or h=='REF': continue
        k=keys[i]; s,w,dec,p,dg=attrs(r); by=len(h)//2; g=val(r,h,std); e,why=predict(r,std,k,by); n+=1
        # what is too large for the receiver is not judged but by its low part
        if why=='abs':
            isb=w in('comp-5','index','comp-x') or w.startswith('binary-') or cls(w)=='comp'
            if isb and (abs(e)>=1<<(8*by-s)): continue
            if isb and cls(w)=='comp' and dg and abs(e)>=10**(dg+2*dec): continue
            if not isb and dg and abs(e)>=10**(dg+2*dec): continue
        if std=='gcos' and k[1] in('DUB','CUB'): continue
        if p or g is None or g!=g: continue
        if g!=e and not (isinstance(g,float) and abs(g-e)<1000 and abs(e)>1e6): bad.setdefault((r if len(sys.argv)<2 else cls(w)+('v' if dec else '')+('s' if s else ''),k[0],k[1],k[2]),{}).setdefault((g,e,why),[]).append(std)
print(n,'judged',sum(len(x) for v in bad.values() for x in v.values()),'against the model')
for k,v in sorted(bad.items()): print(k,{a:','.join(b) for a,b in v.items()})
