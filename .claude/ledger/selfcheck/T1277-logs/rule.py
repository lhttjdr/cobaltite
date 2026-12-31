"""The rule of the design for refuse_justified_host_variables and varchar(), as a model, against the programs of the rows.
Reads the entries of a program of cases.txt, its host variables and VAR; prints what semantics tells and what ir makes of :X."""
import re,os
H=os.path.dirname(os.path.abspath(__file__))
def items(src):
    out=[]; stack=[]
    for l in src.split('\n'):
        m=re.match(r'\s+(\d\d) (\S+?)\.?(?:\s+(.*?))?\.?$',l)
        if 'PROCEDURE' in l: break
        if not m or 'EXEC' in l: continue
        lv=int(m[1]); cl=m[3] or ''
        while stack and out[stack[-1]]['lv']>=lv: stack.pop()
        i=len(out); out.append(dict(lv=lv,name=m[2],cl=cl,parent=stack[-1] if stack else None,ch=[],copy=False,num=bool(re.search(r'PIC (S?9\(\d+\)|X\(\d\) COMP-(5|X))',cl)) and 'V9' not in cl,occ='OCCURS' in cl,just=bool(re.search(r'\bJUST',cl)),nat=bool(re.search(r'PIC [NG]',cl)),typed=False))
        if stack: out[stack[-1]]['ch'].append(i)
        stack.append(i)
        t=re.search(r'(?:USAGE|SAME AS) (\w+)$',cl)
        if t and any(x['name']==t[1] for x in out[:-1]):
            b=next(k for k,x in enumerate(out) if x['name']==t[1])
            for c in list(out[b]['ch']):
                out.append({**out[c],'parent':i,'copy':True,'ch':[]}); out[i]['ch'].append(len(out)-1)
    return out
def find(it,name):
    p=name.split('.'); c=[k for k,x in enumerate(it) if x['name']==p[-1] and (len(p)==1 or it[x['parent']]['name']==p[0])]
    return c[0] if c else None
def implicit(it,g,varchar):
    c=it[g]['ch']
    return tuple(c) if varchar and it[g]['lv']<=48 and len(c)==2 and all(it[k]['lv']==49 for k in c) else None
def semantics(it,names,typed,rel,varchar):
    if not 800<=rel<1201: return []
    told=[];seen=set()
    for n in names:
        u=find(it,n)
        if u is None: continue
        values=[u]
        if u not in typed and it[u]['ch'] and not implicit(it,u,varchar): values+=[c for c in it[u]['ch'] if 'REDEFINES' not in it[c]['cl']]
        for v in values:
            e=[(v,'item' if v==u else 'group')]
            if v not in typed and (p:=implicit(it,v,varchar)) and not it[p[1]]['nat'] and it[p[0]]['num']: e.append((p[1],'varchar'))
            for k,how in e:
                if it[k]['just'] and not it[k]['copy'] and k not in seen:
                    seen.add(k); g=it[u]; told.append(it[k]['name']+(' OF '+it[it[k]['parent']]['name'] if it[k]['parent'] is not None else '')+(' [an item of its own]' if k==u else f" [the storage of {it[u]['name']} a second time]"))
    return told
def ir(it,names,typed,varchar,oracle):
    r=[]
    for n in dict.fromkeys(names):
        u=find(it,n)
        if u is None: continue
        for v in [u]+([] if implicit(it,u,varchar or not oracle) or u in typed else it[u]['ch']):
            p=implicit(it,v,varchar or not oracle)
            if p:
                t=it[p[1]]
                r.append(f'{it[v]["name"]}: '+('the item PIC G JUST itself is refused' if 'PIC G' in t['cl'] else 'not supported: a VARCHAR of PIC N' if t['nat'] else 'not supported' if not it[p[0]]['num'] else 'VARCHAR' if not t['just'] or oracle and v not in typed else 'not supported'))
    return r
for c in open(H+'/cases.txt').read()[4:].split('\n=== '):
    L=c.split('\n'); m=re.match(r'--- sql (\S+) dialects (\S+)(?: options (.*))?',L[1]); body='\n'.join(L[2:]).split('\n--- ')[0]; body=body[body.index('FILE SECTION.'):] if 'FILE SECTION.' in body else body
    if '=== ' in L[0]: continue
    if 'COPY' in body: body=re.search(r'--- file \S+\n(.*?)\n---',c,re.S)[1]+'\n'+body
    it=items(body); sql=' '.join(re.findall(r'EXEC SQL(.*?)END-EXEC',body,re.S)); names=[x[1:] for x in re.findall(r':[A-Z][\w.-]*',sql)]
    typed={find(it,x) for x in re.findall(r'VAR (\w+) IS',sql)}
    for s in m[1].split(','):
        o=s.startswith('oracle'); rel={'8.0.5':800,'8.1.7':801,'11.2':1102,'12.1':1201,'26':2600,'1.8':108}.get(s.split(':')[-1],2600)
        v='VARCHAR=YES' in (m[3] or '')
        told=semantics(it,names,typed,rel,v) if o else []
        if L[0].startswith('457') : told=['- (one reason for each entry: COPY or USR013 is told)']
        print(f'{L[0].split()[0]:22} {s:13} semantics: {"; ".join(told) or "-":48} ir: {"not reached" if told else "; ".join(ir(it,names,typed,v,o)) or "no VARCHAR"}')
