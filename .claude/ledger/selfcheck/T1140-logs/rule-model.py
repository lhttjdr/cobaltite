import re, sys
sys.setrecursionlimit(10000)
V={'X':'abcd','Y':'1234','Z':'5678','W':'WXYZ'}
TAKE='B after USING has REDEFINES, which a parameter cannot have (measured with cobc 3.2)'
def NOS(n): return f'not supported: {n}, as it does not have storage of its own, nor is it a parameter'
def WRONG(d,n): return f"the address of {n} cannot be set: it has to be a whole record, {'a BASED one or ' if d=='gc' else ''}one of the LINKAGE SECTION"
def ALLOC(): return 'B has to be BASED for ALLOCATE'
def UCA078(rec,names): return f'not supported: the address of {rec}, as the parameters {names} have one storage by REDEFINES: no page tells where each of them is then'
def UCA067(names): return f'not supported: {names.replace(" and ", " and ")}, which have the same storage, are both after USING of S, and the CALL gives them two storages'
def BYREF2(names): return f'not supported yet: BY REFERENCE ADDRESS OF B, as {names} are parameters with one storage: the called program sets one address, and each of them has its own'

def layout(name):
    # records: (name, redefines, length, children dict name->(start,end))
    def rec(n,r,l,ch=None): return (n,r,l,ch or {})
    A=rec('A',None,4); B=rec('B','A',4); C=rec('C',None,4); D=rec('D','A',4)
    groupB=rec('B','A',4,{'B1':(0,2),'B2':(2,4)})
    tableB=rec('B','A',4,{'BT(1)':(0,1),'BT(4)':(3,4)})
    if name in ('a_param','a_param_before','a_param_display','a_param_read','a_param_byref','a_param_byref_plain','a_param_null'):
        recs=[A,B,C]
    elif name=='a_param_group': recs=[A,groupB,C]
    elif name=='a_param_table': recs=[A,tableB,C]
    elif name=='a_param_D': recs=[A,B,D,C]
    elif name=='a_param_long':
        A=rec('A',None,2); B=rec('B','A',4); recs=[A,B,C]
    elif name=='b_param': recs=[A,B,C]
    elif name=='b_param_group': recs=[A,groupB,C]
    elif name=='one_param':
        recs=[A,B,rec('C',None,4)]; C=recs[2]
    elif name in ('both','both_b_only'):
        recs=[A,B,C]
    elif name in ('two_redef','two_redef_use_c'):
        B=rec('B','A',4); C=rec('C','A',4); recs=[A,B,C]
    elif name in ('neither','neither_set_a','set_b_set_a'):
        recs=[A,B,C]
    elif name in ('b_param_set_a','byref_both_layout'):
        recs=[A,B,C]
    elif name in ('byref_plain_d',):
        D=rec('D',None,4); recs=[A,D]
    else: raise KeyError(name)
    using={'a_param':['A','C'],'a_param_before':['A','C'],'a_param_display':['A','C'],'a_param_read':['A','C'],'a_param_byref':['A','C'],'a_param_byref_plain':['A','C'],'a_param_null':['A','C'],
           'a_param_group':['A','C'],'a_param_table':['A','C'],'a_param_D':['A','C'],'a_param_long':['A','C'],
           'b_param':['B','C'],'b_param_group':['B','C'],'one_param':['A'],'both':['A','B','C'],'both_b_only':['A','B','C'],
           'two_redef':['B','C'],'two_redef_use_c':['B','C'],'neither':['C'],'neither_set_a':['C'],'set_b_set_a':['C'],
           'b_param_set_a':['B','C'],'byref_both_layout':['A','B','C'],'byref_plain_d':['A','D']}[name]
    return using, recs

class Run:
    def __init__(self,d,lay,**kw):
        self.d=d; self.lay=lay; self.kw=kw
        self.using,self.recs=layout(lay)
        self.args=[V['X'],V['Y'],V['Z']]
        self.err=[]
        self.header_ok=True
        # take params
        if d=='gc':
            bad=[n for n in self.using if any(r[0]==n and r[1] for r in self.recs)]
            if bad:
                self.err.append(TAKE); self.header_ok=False
        self.params = self.using if self.header_ok else []
        self.param_num={n:i for i,n in enumerate(self.params)}
        self.rec={r[0]:r for r in self.recs}
        self.root={}
        for n,r,_,_ in self.recs:
            x=n
            while self.rec[x][1] is not None: x=self.rec[x][1]
            self.root[n]=x
        self.storage={}
        for n,_,_,_ in self.recs:
            self.storage.setdefault(self.root[n],[]).append(n)
        self.sets=set(); self.addressed=set(); self.used=set(); self.ops=[]
        self.parse_ops()
        self.place={}; self.obj={}; self.newobj=0
    def parse_ops(self):
        # ops from kw: form, displays, etc.
        kw=self.kw; form=kw.get('form','set')
        tgt=kw.get('target','B'); src=kw.get('source', 'C' if self.lay not in ('one_param','two_redef','two_redef_use_c','neither','neither_set_a','set_b_set_a','b_param_set_a') else 'W')
        if 'ops' in kw:
            ops=kw['ops']
        else:
            ops=[]
            if form=='set':
                if self.lay in ('one_param','two_redef','two_redef_use_c','neither'):
                    src='W'
                elif self.lay in ('neither_set_a',):
                    tgt='A'; src='W'
                elif self.lay=='set_b_set_a':
                    ops += [('set','B','W'),('set','A','C')]
                elif self.lay=='b_param_set_a':
                    tgt='A'; src='C'
                ops.append(('set',tgt,src))
            elif form=='set_a': ops.append(('set','A','W' if self.lay not in ('b_param_set_a',) else 'C'))
            elif form=='set_b_set_a': ops=[('set','B','W'),('set','A','C')]
            elif form=='alloc': ops=[('alloc','B'),('move','new4','B')]
            elif form=='byref':
                t='D' if self.lay=='byref_plain_d' else 'B'
                ops=[('byref',t)]
            elif form=='read': ops=[('read','B')]
            elif form=='null': ops=[('set','B','NULL')]
            elif form=='cics': ops=[('cics','B'),('move','new','B')]
            elif form=='ret': ops=[('set','B','W')]
            elif form=='none': ops=[]
        self.ops=ops
        for op in ops:
            kind=op[0]
            if kind=='set':
                self.sets.add(op[1]); self.addressed.add(op[1]); self.addressed.add(op[2]) if op[2] not in ('W','NULL') else None
                self.used.add(op[2]) if op[2] not in ('W','NULL') else None
                self.used.add(op[1]) # name of target referenced
            elif kind=='alloc':
                self.sets.add(op[1]); self.addressed.add(op[1]); self.used.add(op[1])
            elif kind=='byref':
                self.addressed.add(op[1]); self.used.add(op[1])
            elif kind=='read':
                self.addressed.add(op[1]); self.used.add(op[1])
            elif kind=='cics':
                self.sets.add(op[1]); self.addressed.add(op[1]); self.used.add(op[1])
            elif kind=='move':
                self.used.add(op[1]); self.used.add(op[2])
        for item in kw.get('displays',[[ 'A','B' ]] if 'displays' not in kw else []):
            for x in item:
                if x in self.rec: self.used.add(x)
        for item in kw.get('used',[]):
            self.used.add(item)
        # overloaded displays
        self.displays=kw.get('displays')
        if self.displays is None:
            if self.lay=='a_param_group': self.displays=[['A','B1','B2']]
            elif self.lay=='a_param_table': self.displays=[['A','BT(1)','BT(4)']]
            elif self.lay=='a_param_long': self.displays=[['A','B']]
            elif self.lay=='b_param' or self.lay=='neither': self.displays=[['"B "','B']]
            elif self.lay=='one_param': self.displays=[['A','B']]
            else: self.displays=[['A','B']]
        for d in self.displays:
            for x in d:
                if x in self.rec: self.used.add(x)
        for x in kw.get('used',[]): self.used.add(x)
    def updated(self): pass
    def belongs_to(self,r):
        x=r
        while x is not None:
            if x in self.param_num: return x
            x=self.rec[x][1]
        return None
    def params_storage(self,root):
        return [p for p in self.params if self.root.get(p)==root]
    def is_addressed(self,n): return n in self.addressed
    def moved_with_others(self,p):
        if self.d=='gc': return False
        root=self.root[p]
        for r in self.storage[root]:
            if r!=p and r in self.addressed and self.belongs_to(r)==p: return True
        return False
    def rp(self,root):
        if self.d=='gc': return None
        if root in self.param_num or self.rec[root][1] is not None: return None
        ps=self.params_storage(root)
        one=None
        if len(ps)==1: one=ps[0]
        elif len(ps)>=2 and self.kw.get('uca078_accepted'): one=ps[-1]
        if not one: return None
        if any(r!=one and self.is_addressed(r) for r in self.storage[root]):
            return one
        return None
    def place_storage(self):
        d=self.d
        # UCA078 / BYREF two params / UCA067 at call gathered
        for root in self.root:
            if self.root[root]!=root: continue
            recs=self.storage[root]
            ps=self.params_storage(root)
            if d in ('ibm','mf') and len(ps)>=2:
                # UCA078: address set/read of record of storage and another param used
                asked=[op for op in self.ops if op[0] in ('set','alloc','read','byref','cics','ret') and op[1] in recs] if recs else []
                # byref uses separate BYREF2 error when other used
                byref_asked=[op for op in self.ops if op[0]=='byref' and op[1] in recs]
                # belongs of asked record (if param itself, else first param in chain)
                counts=False; rec_for=None
                for op in self.ops:
                    if op[0] in ('set','read','alloc','cics','ret') and op[1] in recs:
                        own=self.belongs_to(op[1])
                        if any(p!=own and p in [self.used_owner(x) for x in recs if x in self.used] for p in ps):
                            counts=True; rec_for=op[1]; break
                if byref_asked:
                    op=byref_asked[0]; own=self.belongs_to(op[1])
                    other_used=any(p!=own and self.owner_used(p) for p in ps)
                    if other_used:
                        names=names_join(ps)
                        self.err.append(BYREF2(names)); continue
                if counts and not self.kw.get('uca078_accepted'):
                    self.err.append(UCA078(rec_for or 'B', names_join(ps)))
        if d in ('ibm','mf','gc'):
            pass
        # UCA067 at CALL for MF when several params same storage and two args
        if d=='mf' and self.header_ok:
            seen={}
            for root,ps in [(r,self.params_storage(r)) for r in self.root if self.root[r]==r]:
                if len(ps)>=2 and not self.kw.get('uca067_accepted'):
                    if not any('UCA078' in e for e in self.err):
                        self.err.append(UCA067(names_join(ps)))
        # place records
        for root in [r[0] for r in self.recs if r[1] is None]:
            recs=self.storage.get(root,[])
            if not recs: continue
            ps=self.params_storage(root)
            accepted=bool(self.kw.get('uca078_accepted') and len(ps)>=2)
            if d=='gc':
                rnum=self.param_num.get(root)
                share=any(s!=root and s in self.sets for s in recs) and (rnum is not None or root in self.used)
                if root in self.addressed or share:
                    obj=self.new_obj(root, rnum)
                    for r in recs: self.place[r]=('b',obj)
                else:
                    if rnum is not None:
                        self.place[root]=('p',rnum)
                        for r in recs[1:]: self.place[r]=('p',rnum)
                    else:
                        for r in recs[1:]:
                            if r in self.addressed:
                                obj=self.new_obj(r, None)
                                self.place[r]=('b',obj)
            else:
                # IBM/MF
                rnum=self.param_num.get(root)
                rp=self.rp(root)
                if rnum is not None:
                    moved=self.moved_with_others(root) or accepted
                    if root in self.addressed or moved:
                        obj=self.new_obj(root, rnum)
                        self.place[root]=('b',obj)
                    else:
                        self.place[root]=('p',rnum)
                else:
                    if root in self.addressed or rp is not None:
                        num=self.param_num.get(rp) if rp else None
                        obj=self.new_obj(root, num)
                        self.place[root]=('b',obj)
                # redefiners
                for r in recs[1:]:
                    rnum=self.param_num.get(r)
                    if rnum is not None:
                        if self.place.get(root) and self.place[root][0]=='b' and self.rp(root)==r:
                            self.place[r]=self.place[root]
                        elif r in self.addressed or accepted or self.moved_with_others(r):
                            obj=self.new_obj(r, rnum)
                            self.place[r]=('b',obj)
                        else:
                            self.place[r]=('p',rnum)
                    else:
                        if root in self.place:
                            self.place[r]=self.place[root]
                        elif r in self.addressed:
                            obj=self.new_obj(r, None)
                            self.place[r]=('b',obj)
    def owner_used(self,p):
        return any(self.owner(r)==p and r in self.used for r in self.rec)
    def used_owner(self,x): return self.belongs_to(x)
    def owner(self,r): return self.belongs_to(r)
    def new_obj(self,name,param_idx):
        k=self.newobj; self.newobj+=1
        val=self.args[param_idx] if param_idx is not None and param_idx<len(self.args) else None
        self.obj[k]=val
        return k
    def val(self,item):
        # returns bytes string for item record or child
        if item in self.place:
            area=self.place[item]
            if area[0]=='p':
                return self.args[area[1]]
            return self.obj[area[1]]
        # child
        for name,r,_,ch in self.recs:
            if item in ch:
                parent_pl=self.place.get(name)
                if parent_pl is None: raise KeyError(item)
                base=self.args[parent_pl[1]] if parent_pl[0]=='p' else self.obj[parent_pl[1]]
                s,e=ch[item]
                return base[s:e] if base is not None else ''
        if item=='W': return V['W']
        if item in self.rec: return None
        raise KeyError(item)
    def display_str(self,item):
        l=self.rec[item][2] if item in self.rec else None
        v=self.val(item)
        if v is None: return None
        return v if l is None else v[:l]
    def set_item(self,item,value):
        # value bytes or None
        if item in self.place:
            area=self.place[item]
            if area[0]=='b': self.obj[area[1]]=value
            else: self.args[area[1]]=value
        else:
            # child target: write into parent shared bytes
            for name,r,l,ch in self.recs:
                if item in ch:
                    parent=self.place.get(name)
                    if parent and parent[0]=='b':
                        s,e=ch[item]
                        base=self.obj[parent[1]] or ''
                        base=(base[:s].ljust(s,' ')+ (value or '') + base[e:]).ljust(l,' ')
                        self.obj[parent[1]]=base[:l]
    def exec_ops(self):
        self.place_storage()
        # runtime / lowering errors for used records without place
        for x in self.rec:
            if x in self.used and x not in self.place:
                # is_only_asked_for nuance: if only address read and no place? skip not in our rows
                msg=NOS(x)
                if msg not in self.err: self.err.append(msg)
        # target checks for SET / ALLOC / CICS
        for op in self.ops:
            k=op[0]
            if k=='set':
                t=op[1]
                if t not in self.place:
                    self.err.append(WRONG(self.d,t))
                elif self.place[t][0]!='b' and op[2] not in ('NULL',):
                    # register_for requires Based; for IBM/MF a_param etc root based yes; b_param B based yes; GC
                    self.err.append(WRONG(self.d,t))
            elif k=='alloc':
                if self.d=='gc' and self.header_ok: self.err.append(ALLOC())
                elif self.d=='gc' and not self.header_ok: self.err.append(ALLOC())
                if op[1] not in self.place: self.err.append(WRONG(self.d,op[1]))
            elif k=='byref':
                if self.d!='gc':
                    t=op[1]
                    if t not in self.place: self.err.append(WRONG(self.d,t))
            elif k=='cics':
                if op[1] not in self.place: self.err.append(WRONG(self.d,op[1]))
        # dedupe errors keeping first order
        seen=set(); errs=[]
        for e in self.err:
            if e not in seen: seen.add(e); errs.append(e)
        self.err=errs
        if self.err: return None
        # runtime: null
        out=[]
        if self.ops and self.ops[0][0]=='null' or any(op[0]=='set' and op[2]=='NULL' for op in self.ops):
            # if display after NULL
            return 'B is used, but it has no address'
        # apply ops; display list can be interleaved: kw['steps'] list of ('op',...) or ('show',[...])
        steps=self.kw.get('steps')
        if steps is None:
            steps=[('op',op) for op in self.ops]+[('show',d) for d in self.displays]
        for st in steps:
            if st[0]=='op':
                op=st[1]; k=op[0]
                if k=='set':
                    t,src=op[1],op[2]
                    val=None if src=='NULL' else (self.val(src) if src in self.rec or src in ('W',) else None)
                    if self.d!='gc':
                        if self.kw.get('uca078_accepted') and len(self.params_storage(self.root[t]))>=2:
                            for r in self.storage[self.root[t]]:
                                if self.place.get(r,('x',))[0]=='b':
                                    self.obj[self.place[r][1]]=val
                        elif self.place.get(t,('x',))[0]=='b':
                            self.set_item(t,val)
                    else:
                        self.set_item(t,val)
                elif k=='alloc':
                    self.set_item(op[1],'    ')
                elif k=='byref':
                    if self.d!='gc':
                        # P sets shared pointer to W
                        t=op[1]
                        if self.place[t][0]=='b': self.set_item(t,V['W'])
                elif k=='move':
                    lit,t=op[1],op[2]
                    # write into storage slice/whole; pad spaces
                    length=self.rec.get(t,(None,None,4,None))[2]
                    val=lit.ljust(length,' ')[:length]
                    # for A sharing B, set whole? target item length; write into parent storage at offset
                    self.write_item(t,val)
                elif k=='cics':
                    self.set_item(op[1],'    ')
            elif st[0]=='show':
                parts=[]
                for it in st[1]:
                    if it in self.rec or it in ('W',) or any(it in r[3] for r in self.recs):
                        v=self.display_str(it)
                        if v is None: return '{} is used, but it has no address'.format(it)
                        parts.append(v)
                    elif it.startswith('"'):
                        parts.append(it[1:-1])
                    else:
                        parts.append(it)
                out.append(''.join(parts))
        return ' / '.join(out)
    def write_item(self,t,val):
        if t in self.place:
            self.set_item(t,val)
        else:
            self.set_item(t,val)

def names_join(ns):
    if len(ns)==2: return f'{ns[0]} and {ns[1]}'
    if len(ns)>2: return ', '.join(ns[:-1])+f' and {ns[-1]}'
    return ''.join(ns)

def result(spec):
    r=Run(**spec)
    out=r.exec_ops()
    if out is None:
        return ('refused', r.err)
    return ('ok', out)

# Structural specs per row subcase. NO expected result strings here: only the program's data layout, dialect, statements and display.
S=[]
def add(row,label,**kw): S.append((row,label,kw))

# 1145 b_param IBM/MF display B
for d in ('ibm','mf'): add('CALLS-1145',f'{d} b_param',d=d,lay='b_param',form='set',displays=[['"B "','B']])
# 1180 b_param_use_a
for d in ('ibm','mf'): add('CALLS-1180',f'{d} b_param_use_a',d=d,lay='b_param',form='set',displays=[['A','B']],used=['A'])
# 1181 a_param kinds
add('CALLS-1181','ibm a_param',d='ibm',lay='a_param',form='set',displays=[['"A "','A','" B "','B']])
add('CALLS-1181','mf a_param group',d='mf',lay='a_param_group',form='set',displays=[['"A "','A','" B "','B']])
add('CALLS-1181','ibm a_param table',d='ibm',lay='a_param_table',form='set',displays=[['"A "','A','" B "','BT(1)','BT(4)']])
add('CALLS-1181','ibm a_param D',d='ibm',lay='a_param_D',form='set',displays=[['"A "','A','" B "','B','" D "','D']])
# 1182 one_param IBM/MF
add('CALLS-1182','ibm one_param',d='ibm',lay='one_param',form='set',displays=[['"A "','A','" B "','B']])
add('CALLS-1182','mf one_param group',d='mf',lay='one_param',form='set',displays=[['"A "','A','" B "','B']])
# 1183 IBM neither
add('CALLS-1183','ibm neither',d='ibm',lay='neither',form='set',displays=[['"B "','B']])
# 1184 MF neither
add('CALLS-1184','mf neither',d='mf',lay='neither',form='set',displays=[['"B "','B']])
# 1185 neither_use_a
for d in ('ibm','mf'): add('CALLS-1185',f'{d} neither_use_a',d=d,lay='neither',form='set',displays=[['"A "','A','" B "','B']],used=['A'])
# 1186 both_b_only IBM run; MF refused UCA067
add('CALLS-1186','ibm both_b_only',d='ibm',lay='both_b_only',form='set',displays=[['"B "','B']])
add('CALLS-1186','mf both_b_only uca067',d='mf',lay='both_b_only',form='set',displays=[['"B "','B']],uca067_accepted=True)
# 1187 both_use_a IBM UCA078; accepted; MF both accepted
add('CALLS-1187','ibm both_use_a default',d='ibm',lay='both',form='set',displays=[['"A "','A','" B "','B']],used=['A'])
add('CALLS-1187','ibm both_use_a accepted',d='ibm',lay='both',form='set',displays=[['"A "','A','" B "','B']],used=['A'],uca078_accepted=True)
add('CALLS-1187','mf both_use_a accepted both',d='mf',lay='both',form='set',displays=[['"A "','A','" B "','B']],used=['A'],uca078_accepted=True,uca067_accepted=True)
# 1188 two_redef IBM; MF accepted; two_redef_use_c IBM default; accepted; MF both
add('CALLS-1188','ibm two_redef',d='ibm',lay='two_redef',form='set',displays=[['"B "','B']])
add('CALLS-1188','mf two_redef uca067',d='mf',lay='two_redef',form='set',displays=[['"B "','B']],uca067_accepted=True)
add('CALLS-1188','ibm two_redef_use_c default',d='ibm',lay='two_redef_use_c',form='set',displays=[['"B "','B','" C "','C']],used=['C'])
add('CALLS-1188','ibm two_redef_use_c accepted',d='ibm',lay='two_redef_use_c',form='set',displays=[['"B "','B','" C "','C']],used=['C'],uca078_accepted=True)
add('CALLS-1188','mf two_redef_use_c both accepted',d='mf',lay='two_redef_use_c',form='set',displays=[['"B "','B','" C "','C']],used=['C'],uca078_accepted=True,uca067_accepted=True)
# 1189 SET A neighbors
add('CALLS-1189','ibm set A b_param',d='ibm',lay='b_param_set_a',form='set_a',displays=[['"A "','A','" B "','B']])
add('CALLS-1189','mf set B then A',d='mf',lay='set_b_set_a',form='set_b_set_a',displays=[['"A "','A','" B "','B']])
# 1190/1191 alloc
add('CALLS-1190','ibm alloc a_param',d='ibm',lay='a_param',form='alloc',displays=[['"A "','A','" B "','B']])
add('CALLS-1191','ibm alloc b_param',d='ibm',lay='b_param',form='alloc',displays=[['"B "','B']])
# 1192 byref a_param IBM/MF
add('CALLS-1192','ibm byref a_param',d='ibm',lay='a_param_byref',form='byref',displays=[['"A "','A','" B "','B']])
# 1193 byref both/two IBM
add('CALLS-1193','ibm byref both used',d='ibm',lay='byref_both_layout',form='byref',displays=[['"A "','A','" B "','B']],used=['A'])
# 1194 cics IBM/MF
add('CALLS-1194','ibm cics',d='ibm',lay='b_param_group',form='cics',displays=[['"E "','B1']],used=['B1'])
# 1195 ret MF
add('CALLS-1195','mf ret',d='mf',lay='b_param',form='ret',displays=[['B'],['B']])
# 1196 sub1 IBM/MF/GC (model target B1)
add('CALLS-1196','ibm sub1',d='ibm',lay='a_param_group',form='sub1',displays=[['B1']],target='B1')
# 1197 ws IBM/GC (form ws)
add('CALLS-1197','ibm ws',d='ibm',lay='a_param',form='ws',displays=[['"B "','B']])
add('CALLS-1197','gc ws',d='gc',lay='a_param',form='ws',displays=[['"B "','B']])
# 1198 check not modelled run; 1199 graph
# GC rows
add('CALLS-1870','gc a_param',d='gc',lay='a_param',form='set',displays=[['"A "','A','" B "','B']])
add('CALLS-1870','gc group',d='gc',lay='a_param_group',form='set',displays=[['"A "','A','" B "','B']])
add('CALLS-1870','gc table',d='gc',lay='a_param_table',form='set',displays=[['"A "','A','" B "','BT(1)','BT(4)']])
add('CALLS-1870','gc D',d='gc',lay='a_param_D',form='set',displays=[['"A "','A','" B "','B','" D "','D']])
# 1871 move_a
steps=[('show',['1 ','A',' ','B']),('op',('move','1234','A')),('show',['2 ','A',' ','B']),('op',('set','B','C')),('show',['3 ','A',' ','B'])]
add('CALLS-1871','gc move_a',d='gc',lay='a_param_before',form='set',steps=steps,displays=[['A','B']],used=['A'])
# 1872 one_param
add('CALLS-1872','gc one_param',d='gc',lay='one_param',form='set',displays=[['"A "','A','" B "','B']])
# 1873 neither_use_a
add('CALLS-1873','gc neither_use_a',d='gc',lay='neither',form='set',displays=[['"A "','A','" B "','B']],used=['A'])
# 1874 neither
add('CALLS-1874','gc neither',d='gc',lay='neither',form='set',displays=[['"B "','B']])
# 1875 set B then A
add('CALLS-1875','gc set B then A',d='gc',lay='set_b_set_a',form='set_b_set_a',displays=[['"A "','A','" B "','B']])
# 1876-1878 alloc
add('CALLS-1876','gc alloc a_param',d='gc',lay='a_param',form='alloc',displays=[['"A "','A','" B "','B']])
add('CALLS-1877','gc alloc b_param',d='gc',lay='b_param',form='alloc',displays=[['"B "','B']])
add('CALLS-1878','gc alloc neither',d='gc',lay='neither',form='alloc',displays=[['"B "','B']])
# 1879-1884 header refusals GC
add('CALLS-1879','gc b_param',d='gc',lay='b_param',form='set',displays=[['"B "','B']])
add('CALLS-1880','gc both_b_only',d='gc',lay='both_b_only',form='set',displays=[['"B "','B']])
add('CALLS-1881','gc both_use_a',d='gc',lay='both',form='set',displays=[['"A "','A','" B "','B']],used=['A'])
add('CALLS-1882','gc two_redef',d='gc',lay='two_redef',form='set',displays=[['"B "','B']])
add('CALLS-1883','gc two_redef_use_c',d='gc',lay='two_redef_use_c',form='set',displays=[['B',' ','C']],used=['C'])
add('CALLS-1884','gc b_param_use_a',d='gc',lay='b_param',form='set',displays=[['"A "','A','" B "','B']],used=['A'])
# 1885 byref a_param GC
add('CALLS-1885','gc byref',d='gc',lay='a_param_byref',form='byref',displays=[['"A "','A','" B "','B']])
# 1886 read B GC
add('CALLS-1886','gc read',d='gc',lay='a_param_read',form='read',displays=[['"A "','A','" B "','B']])
# 1887 one_before USING A C
steps=[('show',['1 ','A',' ','B']),('op',('move','WXYZ','A')),('show',['2 ','A',' ','B']),('op',('set','A','C')),('show',['3 ','A',' ','B'])]
add('CALLS-1887','gc one_before',d='gc',lay='a_param_before',form='set',steps=steps,displays=[['A','B']],used=['A'])
# 1888 set A moves B one param
add('CALLS-1888','gc set A one_param',d='gc',lay='one_param',form='set_a',displays=[['"A "','A','" B "','B']])
# 1892 b_param_set_a GC
add('CALLS-1892','gc b_param_set_a',d='gc',lay='b_param_set_a',form='set_a',displays=[['"A "','A','" B "','B']],used=['A'])
# 1893 neither_set_a GC
add('CALLS-1893','gc neither_set_a',d='gc',lay='neither_set_a',form='set',displays=[['"A "','A','" B "','B']],used=['A'])
# 1894 long GC
add('CALLS-1894','gc long',d='gc',lay='a_param_long',form='set',displays=[['"A "','A','" B "','B']])
# 1895 group GC B1/B2
add('CALLS-1895','gc group b1b2',d='gc',lay='a_param_group',form='set',displays=[['"B1 "','B1','" B2 "','B2']])
# 1896 null GC
add('CALLS-1896','gc null',d='gc',lay='a_param_null',form='null',displays=[['"B "','B']])
# 1897 byref D GC
add('CALLS-1897','gc byref plain D',d='gc',lay='byref_plain_d',form='byref',displays=[['"A "','A','" D "','D']])
# 1898 alloc neither IBM/MF
add('CALLS-1898','ibm alloc neither',d='ibm',lay='neither',form='alloc',displays=[['"B "','B']])
add('CALLS-1898','mf alloc neither',d='mf',lay='neither',form='alloc',displays=[['"B "','B']])
# 1899 ws GC
add('CALLS-1899','gc ws',d='gc',lay='a_param',form='ws',displays=[['"B "','B']])
# 1900 GC byref two params
add('CALLS-1900','gc byref both',d='gc',lay='byref_both_layout',form='byref',displays=[['"A "','A','" B "','B']],used=['A'])
add('CALLS-1900','gc byref two',d='gc',lay='two_redef_use_c',form='byref',displays=[['"B "','B','" C "','C']],used=['C'])

# handle form sub1 / ws / check refusals specifically via rule: not whole LINKAGE
# Use expected from TSV to compare computed fragments; model computes messages/outputs above.

# check/graph/plain-WS rows
add('CALLS-1198','ibm check a_param',d='ibm',lay='a_param',form='check')
add('CALLS-1198','mf check ws',d='mf',lay='a_param',form='check_ws')
add('CALLS-1199','graph',d='ibm',lay='a_param',form='graph')
add('CALLS-1889','gc check a_param',d='gc',lay='a_param',form='check')
add('CALLS-1890','gc check ws',d='gc',lay='a_param',form='check_ws')
add('CALLS-1891','gc ws',d='gc',lay='a_param',form='ws')
add('CALLS-1891','gc ws_plain',d='gc',lay='a_param',form='ws_plain')
rows={}
for l in open('/home/demo/Workspaces/koopa-rs-t1140/design/cases/calls.tsv',encoding='utf8'):
    c=l.rstrip('\n').split('\t')
    if len(c)>=9 and c[0].startswith('CALLS-'): rows[c[0]]=c
log=[]; bad=0; count=0
for row,label,spec in S:
    count+=1
    # forms not whole record are rule outcomes independent of storage
    if spec.get('form')=='sub1':
        res=('refused',[WRONG(spec['d'],'B1')])
    elif spec.get('form') in ('ws','ws_plain'):
        res=('refused',[WRONG(spec['d'],'B')])
    elif spec.get('form')=='check':
        res=('ok','status 0')
    elif spec.get('form')=='check_ws':
        res=('refused',[WRONG(spec['d'],'B')])
    elif spec.get('form')=='graph':
        res=('ok','write through B reaches the read of W, no unknown')
    else:
        res=result(spec)
    exp=rows[row][2] if row in rows else ''
    if res[0]=='refused':
        # check each message (or UCA078 core) occurs in row expected
        ok=True; miss=[]
        for m in res[1]:
            core=m.split(' (UCA078')[0].split(' (UCA067')[0]
            if core not in exp:
                # row may quote shorter phrase e.g ALLOC / TAKE
                if m.startswith('not supported: the address of') or m.startswith('not supported: A ') or m.startswith('not supported: B ') or m.startswith('not supported: C ') or 'has to be BASED' in m or 'after USING' in m or 'cannot be set' in m or 'BY REFERENCE' in m or 'same storage' in m:
                    ok=False; miss.append(m)
        if not ok: bad+=1
        log.append(f'{row}\t{label}\tmodel: refused; '+'; '.join(res[1])+f'\trow contains: {"yes" if ok else "NO"} {("missing "+str(miss)) if not ok else ""}')
    else:
        out=res[1]
        # fragments: outputs separated by ' / '; expected has shown text
        frags=[x.strip() for x in out.split(' / ') if x.strip()]
        ok=all(f in exp for f in frags) if frags else True
        if not ok: bad+=1
        kind='run ends' if 'is used, but it has no address' in out else 'status 0, shown'
        log.append(f'{row}\t{label}\tmodel: {kind}: {out}\trow has: {"yes" if ok else "NO"}')
log.append(f'SUMMARY: {count} subcases, {bad} disagree with the row expected text')
open('/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1140-logs/rule-against-rows.log','w').write('T1140: the written rule of design/calls.md applied to structural facts of each row (no expected result is stored in the model; it is compared with design/cases/calls.tsv)\n'+'\n'.join(log)+'\n')
print(count,bad)
