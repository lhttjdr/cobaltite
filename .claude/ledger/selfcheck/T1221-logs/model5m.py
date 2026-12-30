# model4.py <folder>...: round 4 of the design (lines, statements, edges, paragraphs, sections) against run --coverage
import re,json,sys,os,collections,glob
MUT=os.environ.get('MUT','')
tot=collections.Counter(); wrong=[]; n_prog=0
strip=lambda l:re.sub(r'"(\\.|[^"\\])*"','""',l)
def tell(kind,told,count,d,what,no='not known'):
    if told is None: tot[kind,no]+=1; return
    tot[kind,told]+=1
    if told!=int(count>0): wrong.append((os.path.basename(d),kind,what,'run',count,'told',told))
for d in sys.argv[1:]:
    try: x=open(d+'/jacoco.xml').read(); left=open(d+'/left.txt').read().split('\n'); run=json.load(open(d+'/run.json')); G=[json.loads(l) for l in open(d+'/out/graph.ndjson')]
    except (OSError,ValueError): continue
    whole=left[0].endswith(' whole'); rec=set(left[1:]); n_prog+=1
    st={}; lines=collections.defaultdict(list)
    for f,b in re.findall(r'<sourcefile name="([^"]+)">(.*?)</sourcefile>',x,re.S):
        text=open(d+'/classes/'+f,errors='replace').read(); src=['']+text.split('\n')
        cov={int(n):int(c)>0 for n,c in re.findall(r'<line nr="(\d+)" mi="\d+" ci="(\d+)"',b)}
        t=re.search(r'COBOL_LINES = \{(.*?)\};',text,re.S); ent=[(int(a),p) for a,p in re.findall(r'"(\d+) ([^"\\]+)\\n"',t[1])] if t else []
        meth={}; cur=None; k=[]
        for n,l in enumerate(src):
            s=len(l)-len(l.lstrip())
            if re.match(r'^\s*((public|private|static|final|abstract)\s+)*class ',l): k.append(s)
            elif k and cur is None and s==k[-1]+4 and l.rstrip().endswith('{') and '(' in l: cur=(n,s)
            if cur: meth[n]=cur[0]
            if cur and l==' '*cur[1]+'}': cur=None
            elif cur is None and k and l==' '*k[-1]+'}': k.pop()
        R={n for n in range(len(src)) if f'{f}:{n}' in rec}; RM={meth.get(n) for n in R}
        for n in cov:
            p=[q for a,q in ent if a<=n]
            if not p or p[-1]=='-': continue
            s=1 if cov[n] or n in R else 0 if whole and any(cov.values()) and meth.get(n) and (meth[n] not in RM or MUT=='lines') else None
            lines[p[-1]].append((s,cov[n],n in R))
    place=lambda v:None if not v else 1 if any(s==1 for s,_,_ in v) else 0 if all(s==0 for s,_,_ in v) else None
    nodes={}
    for v in G:
        if v['type']=='node' and v['labels']==['Statement']:
            q=v['properties']; nodes[(os.path.basename(q['file']),q['line'],q['column'])]=((q['end_line'],q['end_column']),q.get('text',''))
    for p in run['programs']:
        S=[]; copied=collections.Counter()
        for s in p['statements']:
            q=s['position']; key=(os.path.basename(q['file']),q['line'],q['column']); S.append((key,s)); copied[key]+=1
        if any(s['position']['copy'] for _,s in S) or any(k not in nodes for k,_ in S): tot['program','left out']+=1; continue
        file=S[0][0][0] if S else None; text=open(d+'/'+file,encoding='latin1').read().split('\n') if file else []
        ext={k:nodes[k][0] for k,_ in S}; keys=sorted(k for k,_ in S)
        inside=lambda a,b:a!=b and a[1:]<b[1:]<=ext[a]
        parent={}; stack=[]
        for k in keys:
            while stack and not inside(stack[-1],k): stack.pop()
            parent[k]=stack[-1] if stack else None; stack.append(k)
        kids=collections.defaultdict(list); [kids[parent[k]].append(k) for k in keys]
        own={k:next((lines[l] for l in lines if (os.path.basename(l.rsplit(':',2)[0]),int(l.rsplit(':',2)[1]),int(l.rsplit(':',2)[2]))==k),[]) for k in keys}
        phr=collections.defaultdict(list)
        for l,v in lines.items():
            a,b,c=l.rsplit(':',2); q=(os.path.basename(a),int(b),int(c))
            if q in own or q[0]!=file: continue
            around=[k for k in keys if inside(k,q)]
            if around: phr[max(around)]+=v
        up=lambda k:nodes[k][1].upper()
        state={}
        for k in reversed(keys):
            s=place(own[k])
            if 1 in [state[c] for c in kids[k]] or place(phr[k])==1: s=1
            elif not own[k] and phr[k] and place(phr[k])==0 and all(state[c]==0 or not own[c] and not phr[c] for c in kids[k]) and 'TEST AFTER' not in ' '.join(up(k).split()): s=0
            state[k]=s
        run_of={k:s['count'] for k,s in S}
        for k,s in S: tell('statement',state[k],s['count'],d,k,'no code' if not own[k] and not phr[k] else 'not known')
        def between(a,b):
            if a[0]==b[0]: return text[a[0]-1][a[1]:b[1]-1]
            return ' '.join([text[a[0]-1][a[1]:]]+[l[7:72] if len(l)>7 else '' for l in text[a[0]:b[0]-1]]+[text[b[0]-1][:b[1]-1]])
        by=collections.defaultdict(list); [by[b['statement']].append(b) for b in p['branches']]
        idkey={s['id']:k for k,s in S}
        for sid,B in by.items():
            k=idkey[sid]; verb=up(k).split()[0]; first={}; of=collections.defaultdict(list); phase=None; at=(k[1],k[2]); w=0
            for c in kids[k]:
                g=re.sub(r"'[^']*'|\"[^\"]*\"",'',between(at,(c[1],c[2]))).upper(); at=ext[c]
                if verb=='IF': phase='false' if re.search(r'\bELSE\b',g) else phase or 'true'
                elif verb=='EVALUATE':
                    n=len(re.findall(r'\bWHEN\b',g)); w+=n
                    if n: phase='when:other' if re.search(r'\bWHEN\s+OTHER\b',g) else f'when:{w}'
                elif verb=='PERFORM': phase='loop'
                else:
                    m=re.search(r'(NOT\s+)?((AT|ON)\s+)?(NOT\s+)?(INVALID|END|SIZE|OVERFLOW|EXCEPTION)\b(?!-)',g)
                    if m:
                        z={'INVALID':'invalid-key','END':'at-end','SIZE':'size-error','OVERFLOW':'overflow','EXCEPTION':'exception'}[m[5]]; phase=('not-' if m[1] or m[4] else '')+z
                    elif phase is None: phase='?'
                of[phase].append(c); first.setdefault(phase,c)
            t={}
            after='TEST AFTER' in ' '.join(up(k).split())
            for i,b in enumerate(B):
                c=b['case']
                if state[k]==0: t[i]=0
                elif any(state[q]==1 for q in of[c]) and not (verb=='PERFORM' and after and MUT!='after'): t[i]=1
                elif (verb in('IF','EVALUATE') or 'body' in MUT) and c in first and own[first[c]] and state[first[c]]==0: t[i]=0
                else: t[i]=None
            if (verb in('IF','EVALUATE') or 'ways' in MUT) and state[k]==1:
                v=own[k]+phr[k]; un=[i for i in t if t[i] is None]
                if len(un)==1 and all(t[i]==0 for i in t if i!=un[0]) and len(t)>1 and any(c for _,c,_ in v) and ('left' in MUT or not any(r and not c for _,c,r in v)): t[un[0]]=1
            for i,b in enumerate(B): tell('edge '+(verb if verb in('IF','EVALUATE','PERFORM','READ','CALL') else 'other'),t[i],b['count'],d,(k,b['case']))
        proc=collections.defaultdict(list)
        for k,s in S: proc[s['id'].split(':',1)[1].rsplit('#',1)[0].rstrip('/')].append(k)
        idpar={k:s['id'].split(':',1)[1].rsplit('#',1)[0].split('/')[-1] for k,s in S}
        altered={m for k,_ in S if up(k).startswith('ALTER') for m in re.findall(r'(\S+)\s+TO\b',up(k)[5:])}
        res={}
        for q in p['procedures']:
            kind,i=q['id'].split(':',1); K=proc.get(i.rstrip('/'),[])
            if kind=='paragraph':
                e=any(up(k).startswith('ENTRY') for k in K)
                r=None if e or not K else 1 if any(state[k]==1 for k in K) else 0 if own[min(K)] and state[min(K)]==0 else None
                res[i]=r; tell('paragraph',r,q['count'],d,i)
        for q in p['procedures']:
            kind,i=q['id'].split(':',1)
            if kind!='section': continue
            K=proc.get(i,[]); name=i.split('/')[-1]; P=[r for a,r in res.items() if a.startswith(i+'/')]
            jump=any(state[k]==1 and (MUT=='alter' or not (up(k).startswith('GO') and idpar[k] in altered)) and re.fullmatch(r'(PERFORM|GO\s+TO|GO)\s+'+re.escape(name)+r'(\s+(THRU|THROUGH)\s+\S+)?'+('.*' if MUT=='times' else ''),up(k).strip()) for k,_ in S)
            e=any(up(k).startswith('ENTRY') for k in K)
            r=None if e else 1 if jump or any(state[k]==1 for k in K) or MUT=='section' and 1 in P else 0 if (P or K or MUT=='empty') and all(z==0 for z in P) and all(state[k]==0 for k in K) else None
            tell('section',r,q['count'],d,i)
print(n_prog,'programs')
for k in sorted({k for k,_ in tot}): print('%-14s'%k,{str(b):v for (a,b),v in tot.items() if a==k})
print('zeros told',sum(v for (a,b),v in tot.items() if b==0),'ones',sum(v for (a,b),v in tot.items() if b==1)); print(len(wrong),'wrong'); [print(*w) for w in wrong[:60]]
