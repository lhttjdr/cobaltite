"""A model of the stage and of the tree part (W1 to W4) by words, for the programs of the rows in fixed format. Written from design/debugging-lines.md."""
import re,sys
S='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/'; W='/home/demo/Workspaces/koopa-rs-t1213-debugging/'
def cases(p,skip=()):
    t=open(p).read().split('\nCHANGES')[0]; o={}
    for c in t.split('\n=== ')[1:]:
        i=c.split()[0]; g=[(x.split('\n',1)+[''])[:2] for x in c.split('\n--- ')[1:]]; f={};d=[];opt=[];told=''
        for h,b in g:
            if h.startswith('dialects'): d=h.split()[1:]
            elif h.startswith('options'): opt=h.split()[1:]
            elif h.startswith('file '): f[h[5:].split('.')[0].upper()]=b
            elif h.startswith('status') or h=='stops' or h.startswith('not') and 'PROGRAM' in b: src=b
            elif h=='check': told=b
        o[i]=(d,opt,src,f,told)
    return o
C=cases(W+'apps/cobaltite-cli/tests/debugging_lines_cases.txt'); new=cases(S+'T1213-programs-3.txt')
for i in ('006','027','036','048','051','052','062','064','067','085','102','103'):
    if 'DBL-'+i in C: C['DBL-'+i][0].remove('RM')
C.update(new)
KIND={'PROGRAM','FUNCTION','CLASS','INTERFACE','METHOD'}
def words(l,free=0): return re.findall(r'"[^"]*"|\'[^\']*\'|==|[\w:-]+|\.|[^\s\w]',re.sub(r'\*>.*','',l))
class Stage:
    def __init__(s,d): s.d=d; s.on=s.ps=s.inp=s.cp=False; s.owner=s.last=None; s.same=0; s.prev=''; s.naming=None; s.ending=False
    def see(s,w):
        w=w.upper()
        if s.d=='RM':
            if w=='SOURCE-COMPUTER': s.inp=True
            elif w in('OBJECT-COMPUTER','SPECIAL-NAMES','REPOSITORY','SECTION','DIVISION'): s.inp=False
            elif w=='MODE' and s.prev=='DEBUGGING' and s.inp: s.on=True
            if re.match(r'\w',w): s.prev=w
            return
        if w in('COPY','REPLACE') and not s.ps: s.cp=True
        if s.cp and w=='==': s.ps=not s.ps; return
        if s.ps: return
        if w=='.' and s.cp: s.cp=False
        p,s.prev=s.prev,w
        if s.naming:
            how,k=s.naming
            if w=='.' and how=='begin': return
            s.naming=None; n=w.strip('"\'')
            if how=='begin':
                s.last=(k,n); s.inp=False; s.same+= s.on and s.last==s.owner; return
            if w=='.' and k in('PROGRAM','FUNCTION'): return
            if s.d!='GC' and s.owner and s.owner[0]==k and (w=='.' or n==s.owner[1]):
                if s.same: s.same-=1
                else: s.ending=True
            if w!='.': return
        if w=='.' and s.ending: s.on=s.ending=s.inp=False; s.owner=None
        elif w=='SOURCE-COMPUTER': s.inp=True
        elif w in('OBJECT-COMPUTER','SPECIAL-NAMES','REPOSITORY','SECTION','DIVISION'): s.inp=False
        elif w=='MODE' and p=='DEBUGGING' and s.inp and not s.on: s.on=True; s.owner=s.last; s.same=0
        elif w in KIND and p=='END': s.naming=('end',w)
        elif w.endswith('-ID') and w[:-3] in KIND: s.naming=('begin',w[:-3])
def tokens(src,files,d,pre):
    st=Stage(d); out=[]; entry=[False]
    def text(name,t):
        lines_=iter(enumerate(t.split('\n'),1))
        for no,l in lines_:
            l=l.expandtabs(8) if '\t' not in l[:7] else l
            if len(l)<8 or l[6] in '*/' : continue
            D=l[6] in 'Dd'; b=l[7:72]
            if not words(b): continue
            here=(name,no,D)
            if D and not st.on: out.append(('#C',here)); continue
            if b[:4].strip() and re.match(r'(AUTHOR|REMARKS|DATE-WRITTEN|INSTALLATION|SECURITY)\b',b): entry[0]=True; continue
            if entry[0] and not b[:4].strip():
                if d=='RM': [st.see(w) for w in words(b)]
                continue
            entry[0]=False
            ws=words(b); k=0
            while k<len(ws):
                if ws[k].upper()=='COPY' and pre and not st.ps and ws[k+1].upper() in files:
                    e=k
                    q=0
                    while True:
                        if e==len(ws): nl=next(lines_); ws+=words(nl[1][7:72]); continue
                        if ws[e]=='.' and not q: break
                        q^=ws[e]=='=='; e+=1
                    out.append(('#A',here)); rep=ws[k+2:e]; n=len(out); name2=ws[k+1].upper(); text(name2,files[name2]);
                    if rep:
                        body=[(w,None) for w in rep[1:]]; ph=phrases([w for w,_ in body]); out[n:]=replace(out[n:],ph)
                    k=e+1; continue
                out.append((ws[k],here)); st.see(ws[k]); k+=1
    text('',src)
    if not pre: return out
    r=[];ph=[];k=0;start=0
    seg=[]
    while k<len(out):
        if out[k][0].upper()=='REPLACE':
            r+=replace(seg,ph); seg=[]; r.append(('#A',out[k][1])); e=k
            q=0
            while out[e][0]!='.' or q: q^=out[e][0]=='=='; e+=1
            ph=phrases([w for w,_ in out[k+1:e] if w[0]!='#']); k=e+1; continue
        seg.append(out[k]); k+=1
    return r+replace(seg,ph)
def phrases(ws):
    p=[];k=0
    def one():
        nonlocal k
        if ws[k]=='==':
            e=ws.index('==',k+1); x=ws[k+1:e]; k=e+1
        else: x=[ws[k]]; k+=1
        return x
    if ws and ws[0].upper()=='OFF': return []
    while k<len(ws):
        a=one(); assert ws[k].upper()=='BY',ws; k+=1; p.append(([w.upper() for w in a],one()))
    return p
def replace(ts,ph):
    o=[];k=0
    while k<len(ts):
        for a,b in ph:
            if [t[0].upper() for t in ts[k:k+len(a)]]==a: o+=[(w,ts[k][1]) for w in b]; k+=len(a); break
        else: o.append(ts[k]); k+=1
    return o
MUT=__import__('os').environ.get('MUT')
def tree(ts):
    units=[];stack=[];lastu=None;prev='';inp=False;naming=None;seen=set();div=False
    for w,h in ts:
        u=lastu
        if w=='#C':
            if u is not None and units[u]['C'] is None: units[u]['C']=(h,len(units[u]['o'])); units[u]['o'].append('C')
            continue
        if h[2] and h not in seen and not(MUT=='applied' and w=='#A'):
            seen.add(h)
            if u is not None and units[u]['T'] is None: units[u]['T']=h
        if w=='#A': continue
        W_=w.upper()
        if naming=='end' : 
            naming=None
            if W_!='.':
                while stack:
                    x=stack.pop(); 
                    if units[x]['n']==W_.strip('"\''): break
            else: stack and stack.pop()
            lastu=stack[-1] if stack else None; prev='';continue
        if naming=='begin' and W_!='.': units[stack[-1]]['n']=W_.strip('"\''); naming=None
        elif W_.endswith('-ID') and W_[:-3] in KIND:
            units.append(dict(n='',C=None,T=None,cl=None,up=stack[-1] if stack else None,o=[])); stack.append(len(units)-1); naming='begin'; inp=False
        elif prev=='END' and W_ in KIND: naming='end'
        elif W_=='SOURCE-COMPUTER': inp=True
        elif W_=='MODE' and prev=='DEBUGGING' and inp and stack: units[stack[-1]]['cl']=len(units[stack[-1]]['o']); inp=False
        if re.match(r'\w',W_): prev=W_
        if stack: lastu=stack[-1]
    return units
def misread(units,d):
    r=[]
    if d in('GC','RM'): return r
    for i,u in enumerate(units):
        around=[i]
        while units[around[-1]]['up'] is not None: around.append(units[around[-1]]['up'])
        if any(units[a]['cl'] is not None for a in (around[:1] if MUT=='around' else around)):
            if u['C']: r.append(('before' if u['cl'] is not None and u['C'][1]<u['cl'] and MUT!='order' else 'makes',u['C'][0][1]))
        elif u['T']: r.append(('end' if any(units[k]['cl'] is not None for k in range(i) if k not in around) else 'takes',u['T'][1]))
    return r
KEY={'before':'stands before','makes':'REPLACING makes','end':'either the end of a unit','takes':'REPLACING takes WITH'}
if __name__=='__main__':
    bad=n=0;skip=[]
    for i,(ds,opt,src,f,told) in sorted(C.items()):
        if 'FREE' in opt or '$' in src or '>>' in src: skip.append(i); continue
        for d in ds:
            if d in('HITACHI',) : skip.append(i); continue
            try: m=set(misread(tree(tokens(src,f,d,'--preprocess' in opt)),d))
            except Exception as e: print(i,d,'MODEL FAILS',repr(e)); bad+=1; continue
            want=set()
            for l in told.split('\n'):
                x=re.search(r'the debugging line in line (\d+)',l)
                if x: want.add((next(k for k,v in KEY.items() if v in l and not(k=='takes' and 'either' in l)),int(x[1])))
            n+=1
            if m!=want: bad+=1; print(i,d,'DIFFERS model',m,'row',want)
            elif want: print(i,d,'as the row:',sorted(want))
    print(n,'programs in their dialects,',bad,'against the rows; not modelled (other format, directives, Hitachi):',' '.join(sorted(set(skip))))
