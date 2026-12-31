import re
M='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1140-matrix.tsv'
P='/home/demo/.cobaltite/scratch-moved/T1140/probes/'
cobc={(a,b):c for a,b,c in (l.rstrip('\n').split('\t') for l in open(P+'cobc.tsv'))}
ours={(a,b):f'status {c}: {d}' for a,b,c,d in (l.rstrip('\n').split('\t') for l in open(P+'branch.tsv')) if a.startswith('m_')}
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
        if d=='gc' and stand!='param' and r=='B': return 'CALLS-1924'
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
                if d=='gc' and op=='allocB-setD': continue
                res=model(d,stand,op,r)
                key=f'm_{stand}_{op}_{r.replace("@","at")}'
                ran=ours[(key,d)]
                tried=f't1140-2 (code ee09f02f74) run: {ran[:80]}'
                if d=='gc':
                    std='ibm' if (key,'default') in cobc and 'original definition' in cobc[(key,'default')] else 'default'
                    o=cobc[(key,std)]; checked+=1
                    want={'set':'=set','null':'=null'}.get(res, res if not res.startswith('stops') else '-11')
                    if want not in o: bad.append((key,res,o))
                    tried+=f'; cobc -std={std}: {o[:60]}'
                for way in ('run','compiled','java'):
                    after=res
                    if way=='java' and d=='mf' and stand!='param' and (OPS[op][0] or OPS[op][1]) and not res.startswith('refused'):
                        after='refused: the unlink refusal of Java (CALLS-1184)'
                    new.append('\t'.join([f'address of: {op}', f'then read {r}', f'A {stand}', d, way, tried if way=='run' else 'not run: the same lowering as run (read)', 'model of design: '+after, row(d,stand,op,r)]))
new.append('\t'.join(['address of: allocB-setD','then read B D','A any','gc','run','cobc -std=default: target of ALLOCATE must have BASED clause; -std=ibm and mf run it (cobc.log)','refused: B has to be BASED for ALLOCATE','CALLS-1876; CALLS-1878']))
def cell(*c): new.append('\t'.join(c))
for d in ('ibm','mf'):
    for way in ('run','compiled','java'):
        cell('address of: setB','then read B','A after RETURNING of the header',d,way,'t1140-2 run ret_B: the whole-record message' if way=='run' else 'not run','refused: its own message','CALLS-1922')
        cell('address of: setB','then read B','A a parameter of a method',d,way,('t1140-2 run ibm_see_B, mf_see_B: the whole-record message') if way=='run' else 'not run','refused: its own message','CALLS-1923')
cell('address of: setA','then read A B','A a parameter of a method','mf','run','main run mf_see_A: A=7 A=42 B=42','runs as on main','CALLS-1923')
cell('address of: setA','then read A','A a parameter of a method','ibm','run','main run ibm_see_A: A is used, but it has no address','as on main: a defect of its own','none: not changed by the design (design/calls.md)')
cell('address of: setB','then read A B','A after RETURNING of a FUNCTION-ID','mf','run','main run func_B: the function F gives back A, which B redefines','refused at the header, as on main','none: unchanged header refusal')
for d in ('ibm','gc'):
    cell('address of: setB','then read A B','A after RETURNING of a FUNCTION-ID',d,'run','main run func_B: F is not a program'+('; cobc: in WXYZ WXYZ' if d=='gc' else ''),'refused: user functions are not executed, as on main','none: not this construct')
cell('address of: setB','then read B','A after RETURNING of the header','gc','run','main run ret_B: RETURNING in the header, as cobc does not give its item any storage; cobc: invalid RETURNING field','refused at the header, as on main','none: unchanged header refusal')
cell('address of: setB','then read B','A a parameter of a method','gc','run','main run meth_B: classes, methods and INVOKE are not there; cobc: class-id is not supported','n/a','none: GnuCOBOL has no methods')
for op,ids in (('D and E set, B C unused','CALLS-1916'),('D set, address of parameter B read','CALLS-1917')):
    for d in ('ibm','mf','gc'):
        for way in ('run','compiled','java'):
            new.append('\t'.join([f'address of: {op}','two redefining parameters','USING B C, A none',d,way,'read: ee09f02f74','refused: header (taking.rs)' if d=='gc' else 'by design; Java refuses the header', 'CALLS-1882' if d=='gc' else ids]))
for who,d,ran,res,ids in (
    ('A a parameter','ibm','second_plain_param: abcd at the second CALL','abcd again','CALLS-1920'),('A a parameter','mf','second_plain_param: abcd at the second CALL','abcd again','CALLS-1920'),('A a parameter','gc','second_plain_param, cobc the same','abcd again','CALLS-1920'),
    ('neither; plain program','ibm','second_plain_B: WXYZ twice','keeps W','CALLS-1921'),('neither; plain program','mf','second_plain_B: no address','NULL','CALLS-1921'),('neither; plain program','gc','second_plain_B: WXYZ twice; cobc the same','keeps W','CALLS-1921'),
    ('neither; INITIAL','ibm','second_initial_B: no address','NULL','CALLS-1925; CALLS-1921'),('neither; INITIAL','mf','second_initial_B: no address','NULL','CALLS-1921'),('neither; INITIAL','gc','second_initial_B: no address; cobc: WXYZ twice','NULL as on main','CALLS-1926'),
    ('neither; RECURSIVE','ibm','second_recursive_B: WXYZ twice','kept, against p. 18','CALLS-1925'),('neither; RECURSIVE','mf','second_recursive_B: RECURSIVE refused','refused as on main','none: unchanged refusal'),('neither; RECURSIVE','gc','second_recursive_B: RECURSIVE refused; cobc: WXYZ twice','refused as on main','none: unchanged refusal'),
    ('neither; THREAD','ibm','second_thread_A: WXYZ twice','kept, against p. 18','CALLS-1925'),('neither; THREAD','mf','second_thread_A: the option thread refused','refused as on main','none: unchanged refusal'),('neither; THREAD','gc','second_thread_A: refused (RECURSIVE)','refused as on main','none: unchanged refusal'),
    ('neither; cancelled','ibm','second_cancel_A: WXYZ twice','kept, against p. 18','CALLS-1925'),('neither; cancelled','mf','second_cancel_A: no address','NULL','CALLS-1921'),('neither; cancelled','gc','second_cancel_A: no address; cobc: WXYZ twice','NULL as on main','CALLS-1926'),
    ('neither; method','ibm','ibm_twicels: its address is that of storage which is gone','kept, against p. 18','CALLS-1925'),('neither; method','mf','mf_twicels: no address','NULL','CALLS-1921')):
    cell('address of: set at the first call only','second CALL',who,d,'run','t1140-2 run '+ran,res,ids)
L=open(M).read().rstrip('\n').split('\n')
L=[l.replace('read: run ends: B is used','read: run ends: A is used') if '\tCALLS-1896' in l else l for l in L if not l.startswith('address of: ')]
open(M,'w').write('\n'.join(L+new)+'\n')
print('new',len(new),'total',len(L)-1+len(new),'gc checked against cobc',checked,'mismatches',len(bad)); print(bad[:6])
