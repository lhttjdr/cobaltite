import re
M='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1140-matrix.tsv'
OUT='/home/demo/.cobaltite/scratch-moved/T1140/cobc/out.tsv'
cobc=dict(l.rstrip('\n').split('\t') for l in open(OUT))
chain={'A':['A'],'B':['B','A'],'D':['D','A'],'G':['G','B','A']}
OPS={'setB':(['B'],[]),'setB-setD':(['B','D'],[]),'setG':(['G'],[]),'setA':(['A'],[]),'askB':([],['B']),'setB-askD':(['B'],['D']),'allocB-setD':(['B','D'],[])}
READS=['B','D','A','G','@D','@B','@A']
def model(d, stand, op, r):
    given, asked = OPS[op]; x=r.lstrip('@')
    if d=='gc':
        # one address for the whole storage; a parameter has its argument's until set
        if not given and stand!='param':
            return 'null' if r.startswith('@') else 'stops: A is used, but it has no address'
        if r.startswith('@'): return 'set'
        if 'D' in given and 'B' in given: return 'vvvv'
        return 'WXYZ' if given else 'abcd'
    params={'A'} if stand=='param' else set()
    usable = x in params or any(c in given or c in params for c in chain[x])
    if stand=='used' and not ('A' in given or 'A' in params): return 'refused: A, no storage of its own'
    if not r.startswith('@') and not usable: return f'refused: {x}, no storage of its own'
    if r.startswith('@'): return 'set' if given or stand=='param' else 'null'
    if given: return 'vvvv' if 'D' in given and 'B' in given else 'WXYZ'
    return 'abcd' if stand=='param' else f'stops: {x} is used, but it has no address'
def row(d, stand, op, r):
    res=model(d,stand,op,r)
    if op=='askB':
        if d=='gc': return 'CALLS-1886' if stand=='param' else 'CALLS-1918'
        if res.startswith('refused'): return 'CALLS-1912'
        return 'none: no statement gives an address, so as on main (design step 4)'
    if op=='setA': return 'CALLS-1888' if d=='gc' and stand=='param' else 'CALLS-1893' if d=='gc' else 'CALLS-1189'
    if d=='gc':
        if op=='setB-setD': return 'CALLS-1910'
        if op=='setB-askD': return 'CALLS-1911'
        if stand=='param': return 'CALLS-1870'
        return 'CALLS-1913' if r in ('D','G') else 'CALLS-1874' if stand=='unused' and r=='B' else 'CALLS-1873'
    if res.startswith('refused'): return 'CALLS-1180; CALLS-1912' if stand!='param' else 'CALLS-1912'
    if op=='setG': return 'CALLS-1915'
    if op=='allocB-setD': return 'CALLS-1914'
    if op=='setB-setD': return 'CALLS-1910'
    if op=='setB-askD': return 'CALLS-1911'
    return 'CALLS-1181' if stand=='param' else 'CALLS-1183; CALLS-1184'
new=[]; bad=[]; checked=0
for stand in ('param','used','unused'):
    for op in OPS:
        for r in READS:
            for d in ('ibm','mf','gc'):
                if d=='gc' and (op=='setG' or r=='G' and f'{stand}_{op}_G' not in cobc): continue
                if d=='gc' and op=='allocB-setD': continue
                res=model(d,stand,op,r)
                key=f'{stand}_{op}_{r.replace("@","at")}'
                tried='read: ee09f02f74 gives each item its own pointer where A has no place'
                if d=='gc' and key in cobc:
                    o=cobc[key]; checked+=1
                    want={'set':'=set','null':'=null'}.get(res, res if not res.startswith('stops') else '-11')
                    if want not in o: bad.append((key,res,o))
                    tried='cobc 3.2 (cobc.log): '+o[:60]
                for way in ('run','compiled','java'):
                    after=res
                    if way=='java' and d=='mf' and stand!='param' and (OPS[op][0] or OPS[op][1]) and not res.startswith('refused'):
                        after='refused: the unlink refusal of Java (CALLS-1184)'
                    new.append('\t'.join([f'address of: {op}', f'then read {r}', f'A {stand}', d, way, tried, 'model of design: '+after, row(d,stand,op,r)]))
for d,why in (('gc','none: cobc refuses REDEFINES of a redefinition (not the original definition), so no GnuCOBOL program has it'),):
    for stand in ('param','used','unused'): new.append('\t'.join(['address of: setG','then read G',f'A {stand}',d,'run',why,'n/a',why]))
    new.append('\t'.join(['address of: allocB-setD','then read B D','A any',d,'run','cobc: target of ALLOCATE must have BASED clause','refused: B has to be BASED for ALLOCATE','CALLS-1876; CALLS-1878']))
for stand,ids in (('after RETURNING','CALLS-1922'),('parameter of a method','CALLS-1923')):
    for d in ('ibm','mf'):
        for way in ('run','compiled','java'):
            new.append('\t'.join(['address of: setB','then read B',f'A {stand}',d,way,'read: ee09f02f74 wrong() tells the whole-record message','message of design (P16)',ids]))
    new.append('\t'.join(['address of: setB','then read B',f'A {stand}','gc','run','cobc: RETURNING not implemented; GnuCOBOL has no methods here','n/a','none: cobc has no such program']))
for op,ids in (('D and E set, B C unused','CALLS-1916'),('D set, address of parameter B read','CALLS-1917')):
    for d in ('ibm','mf','gc'):
        for way in ('run','compiled','java'):
            new.append('\t'.join([f'address of: {op}','two redefining parameters','USING B C, A none',d,way,'read: ee09f02f74','refused: header (taking.rs)' if d=='gc' else 'by design; Java refuses the header', 'CALLS-1882' if d=='gc' else ids]))
for stand,ids in (('param','CALLS-1920'),('unused','CALLS-1921')):
    for d in ('ibm','mf','gc'):
        for way in ('run','compiled','java'):
            new.append('\t'.join(['address of: setB at the first CALL only','second CALL',f'A {stand}',d,way,'cobc 3.2 (cobc.log) second_call, second_neither' if d=='gc' else 'read','abcd again' if stand=='param' else ('NULL (MF unlinked)' if d=='mf' else 'keeps W'),ids]))
L=open(M).read().rstrip('\n').split('\n')
L=[l.replace('read: run ends: B is used','read: run ends: A is used') if '\tCALLS-1896' in l else l for l in L if not l.startswith('address of: ')]
open(M,'w').write('\n'.join(L+new)+'\n')
print('new',len(new),'total',len(L)-1+len(new),'gc checked against cobc',checked,'mismatches',len(bad)); print(bad[:6])
