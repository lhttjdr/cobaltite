#!/usr/bin/env python3
# Model of the S1 exact rule for check and lint (design/mf-linkage-parts.md, "Check, lint and graph").
# One scenario is a storage of items and a list of giving ways; the model follows each way to its
# receiver(s), evaluates the receiver (known leaving -> certain; stays -> nothing; not known -> word),
# and answers for a candidate item D: no_remark / plain / words.

class Storage:
    def __init__(self, root):
        self.root = root
    def item(self, name, start, end):
        return (self.root, name, start, end)

def call_profile(param_size, mode, arg=0, **kw):
    """What a callee does with parameter `param_size` bytes: list (offset, status, word)."""
    if mode == 'part_beyond':
        return [(param_size, 'certain', None)]
    if mode == 'stays':
        return []
    if mode == 'unknown':
        return [(param_size, 'unknown', kw['word'])]
    if mode == 'pass':  # callee passes its parameter (other=whole, or sub=(off,len)) to inner profile
        shift, inner = kw.get('sub', (0, 0)), kw['inner']
        return [(shift[0] + o, st, w) for (o, st, w) in inner]
    raise ValueError(mode)

def library_profile(param_size, routine, length, size, **kw):
    if kw.get('pro_cobol', True) is False and routine.startswith('SQL'):
        return [(param_size, 'unknown', routine)]
    if kw.get('unknown_routine') or kw.get('not_fit') or kw.get('name_in_item'):
        return [(param_size, 'unknown', routine)]
    if kw.get('gives_address'):
        return [(param_size, 'certain', None)]
    if kw.get('reaches_behind'):
        if length is not None and length <= size:
            return []
        return [(param_size, 'certain', None)]
    return []  # stays

class Scenario:
    def __init__(self, root='R'):
        self.st = Storage(root)
        self.w = []
        self.order = 0
    def way(self, item, kind, **kw):
        d = dict(item=item, kind=kind, order=self.order, **kw)
        self.order += 1
        self.w.append(d)
        return d
    def resolve(self, w):
        kind = w['kind']
        A = w['item']
        asize = A[3] - A[2]
        if kind == 'profile':
            return w['profile']
        if kind == 'section':
            # parameter H maps to A at A start; direct uses and inner ways are given in H coordinates
            out = []
            for (off, ln) in w.get('direct_uses', []):
                w.setdefault('used', []).append((off, off + ln))
            seen = w.setdefault('visited', set())
            key = w.get('key')
            if key in seen:
                return out
            if key is not None:
                seen.add(key)
            H = w['param_len']
            for inner in w.get('inner', []):
                ioff = inner.get('item_off', 0)
                ioff_end = ioff + inner.get('item_len', H)
                iw = dict(inner['way'])
                iw['item'] = A  # words name the argument A
                if iw['kind'] == 'section':
                    iw2 = dict(iw)
                    iw2['param_len'] = iw['param_len']
                    # nested section: its parameter stands at ioff in H -> at A+ioff
                    for (o, st, word) in self.resolve(iw2):
                        out.append((ioff + o, st, word))
                else:
                    for (o, st, word) in self.resolve(iw):
                        out.append((ioff + o, st, word))
            return out
        if kind == 'invoke':
            return self.resolve_invoke(w)
        if kind == 'function':
            return [(asize, 'unknown', w['name'])]
        if kind == 'address':
            state = w.get('state', 'none')
            if w.get('kept_by_no_program'):
                return []
            if w.get('passed_unknown'):
                return [(asize, 'unknown', 'ADDRESS')]
            if state == 'certain':
                return [(asize, 'certain', None)]
            if state == 'maybe':
                return [(asize, 'unknown', 'ADDRESS')]
            return []
        if kind == 'library':
            kw = {k: v for k, v in w.items() if k in ('pro_cobol','unknown_routine','not_fit','name_in_item','gives_address','reaches_behind')}
            return [(asize, st, word) for (o, st, word) in library_profile(asize, w['routine'], w.get('length'), w.get('size', asize), **kw)]
        raise ValueError(kind)
    def resolve_invoke(self, w):
        A = w['item']; asize = A[3] - A[2]
        word = ('the method "%s"' % w['method']) if w.get('method') else 'the invoked method'
        if w.get('object_ref') or w.get('missing_parent') or w.get('class_unknown'):
            if w.get('as_instance') and w.get('class_unknown'):
                return [(asize, 'unknown', word)]
            return [(asize, 'unknown', word)]
        methods = w.get('methods', [])  # (name, profile)
        literal = w.get('method')
        if w.get('as_instance'):
            # class known: instance data size (None unknown) vs A
            if w.get('instance_size') is None or w['instance_size'] > asize:
                return [(asize, 'certain', None)]
            return []
        if literal is None:
            out = []
            for (nm, prof) in methods:
                out += prof
            return out
        for (nm, prof) in methods:
            if nm.upper() == literal.upper():
                return prof
        return []  # method not found
    def evaluate(self, D, same_root=True):
        ds, de = D[2], D[3]
        certain = False
        unknown = []
        for w in self.w:
            A = w['item']
            if same_root and A[0] != D[0]:
                continue
            as_ = A[2]
            # direct used intervals relative to A start
            outcomes = self.resolve(w)
            for (lo, hi) in w.get('used', []):
                if ds < as_ + hi and as_ + lo < de:
                    certain = True
            for (off, status, word) in outcomes:
                if ds >= as_ + off:
                    if status == 'certain':
                        certain = True
                    else:
                        unknown.append((w['order'], w.get('word_item', A[1]), word))
        if certain:
            return ('no_remark', [])
        if not unknown:
            return ('plain', [])
        # dedup in source order, group by (item, address?)
        entries = []
        for (order, item, word) in sorted(unknown, key=lambda x: x[0]):
            key = (item, word == 'ADDRESS')
            at = next((i for i, e in enumerate(entries) if e[0] == key), None)
            if at is None:
                entries.append((key, item, word == 'ADDRESS', []))
                at = len(entries) - 1
            if word != 'ADDRESS' and word not in entries[at][3]:
                entries[at][3].append(word)
        texts = []
        for (key, item, is_addr, words) in entries[:2]:
            if is_addr:
                texts.append('the address of %s' % item)
            elif len(words) == 1:
                texts.append('%s, which %s gets' % (item, words[0]))
            elif len(words) == 2:
                texts.append('%s, which %s or %s gets' % (item, words[0], words[1]))
            else:
                texts.append('%s, which %s, %s or others gets' % (item, words[0], words[1]))
        tail = ', or in another way' if len(entries) > 2 else ''
        return ('words', 'unless it is reached through %s%s' % (', or '.join(texts), tail))

# --- scenarios ---
def sc_basic(kind, item_name='A', dname='D', **kw):
    s = Scenario()
    A = s.st.item(item_name, 0, 1); D = s.st.item(dname, 1, 2)
    s.way(A, kind, **kw)
    return s, D

def mk_case(kind, **kw):
    s = Scenario()
    A = s.st.item(kw.pop('aname', 'A'), 0, 1)
    D = s.st.item(kw.pop('dname', 'D'), 1, 2)
    s.way(A, kind, **kw)
    return s, D

def build():
    C = {}
    # Changed rows: known receiver leaves -> no_remark
    leaves_A = lambda param_size, inner=None, sub=None: call_profile(param_size, 'part_beyond')
    C['LKP-114'] = (mk_case('section', param_len=1, inner=[{'item_off':0,'item_len':1,'way':{'kind':'profile','profile':[(1,'certain',None)]}}]), ('no_remark', []))
    # section maps H to A; H passes whole H to T which has part beyond K size 1 -> offset 1 -> D at 1 reached
    C['LKP-115'] = (mk_case('profile', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-116'] = (mk_case('section', key='s1', param_len=1, inner=[
        {'item_off':0,'item_len':1,'way':{'kind':'section','key':'s2','param_len':1,'inner':[{'item_off':0,'item_len':1,'way':{'kind':'profile','profile':[(1,'certain',None)]}}]}}]), ('no_remark', []))
    C['LKP-117'] = (mk_case('profile', profile=[]), ('plain', []))
    C['LKP-118'] = (mk_case('section', param_len=2, inner=[
        {'item_off':0,'item_len':1,'way':{'kind':'profile','profile':[(1,'certain',None)]}}]), ('no_remark', []))
    C['LKP-119'] = (mk_case('invoke', aname='B', method='go', methods=[('go', [(1,'certain',None)])]), ('no_remark', []))
    C['LKP-120'] = (mk_case('address', aname='B', state='certain'), ('no_remark', []))
    C['LKP-121'] = (mk_case('profile', profile=[(1,'unknown','T')]), ('words', 'unless it is reached through A, which T gets'))
    C['LKP-122'] = (mk_case('profile', profile=[]), ('plain', []))  # DAT010: no ways, never words
    C['LKP-123'] = (mk_case('profile', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-124'] = (mk_case('profile', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-125'] = (mk_case('address', state='certain'), ('no_remark', []))
    C['LKP-126'] = (mk_case('address', state='certain'), ('no_remark', []))
    C['LKP-127'] = (mk_case('address', state='certain'), ('no_remark', []))
    C['LKP-128'] = (mk_case('section', param_len=1, inner=[{'item_off':0,'item_len':1,'way':{'kind':'profile','profile':[(1,'certain',None)]}}]), ('no_remark', []))
    C['LKP-129'] = (mk_case('profile', profile=[]), ('plain', []))  # no remark on Z because the use of A overlaps it
    C['LKP-130'] = (mk_case('profile', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-131'] = (mk_case('library', routine='CBL_TOUPPER', length=1, size=1), ('plain', []))
    C['LKP-132'] = (mk_case('profile', profile=[]), ('plain', []))
    C['LKP-133'] = (skew_multi(), ('words', 'unless it is reached through A, which T or U gets'))
    C['LKP-133b'] = (mk_three('T','U','V'), ('words', 'unless it is reached through A, which T, U or others gets'))
    C['LKP-133c'] = (mk_two_items(), ('words', 'unless it is reached through A, which T gets, or B, which U gets'))
    C['LKP-133d'] = (mk_same_prog_two_args(), ('words', 'unless it is reached through B, which U gets, or A, which U gets'))
    C['LKP-133e'] = (mk_two_items_address('none'), ('words', 'unless it is reached through A, which T gets, or B, which U gets'))
    C['LKP-133f'] = (mk_two_items_address('maybe'), ('words', 'unless it is reached through A, which T gets, or B, which U gets, or in another way'))
    C['LKP-134'] = (mk_case('invoke', aname='B', method='go', class_unknown=True), ('words', 'unless it is reached through B, which the method "go" gets'))
    C['LKP-135'] = (mk_before(), ('plain', []))  # item A before B; only items behind B
    C['LKP-136'] = ((Scenario(), Scenario().st.item('D',1,2)), ('plain', []))   # IBM: no words at all
    C['LKP-137'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_TOUPPER', length=None, size=1, reaches_behind=True), ('no_remark', []))
    C['LKP-138'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_TOUPPER', length=2, size=1, reaches_behind=True), ('no_remark', []))
    C['LKP-139'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_TOUPPER', length=1, size=1, reaches_behind=True), ('plain', []))
    C['LKP-139b'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_TOUPPER', length=2, size=1, reaches_behind=True), ('no_remark', []))
    C['LKP-139c'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_TOUPPER', length=None, size=1, reaches_behind=True), ('no_remark', []))
    C['LKP-140'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_OR', length=None, size=1, reaches_behind=True), ('no_remark', []))
    C['LKP-141'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_AND', length=None, size=1, reaches_behind=True), ('no_remark', []))
    C['LKP-142'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_AND', length=2, size=1, reaches_behind=True), ('no_remark', []))
    C['LKP-143'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_NOT', length=None, size=1, reaches_behind=True), ('no_remark', []))
    C['LKP-144'] = (mk_case('profile', aname='A', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-145'] = (mk_case('library', aname='QA', dname='QD', routine='SQLADR', gives_address=True), ('no_remark', []))
    C['LKP-146'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_READ_FILE', length=None, size=1), ('plain', []))
    C['LKP-147'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_GET_OS_INFO', unknown_routine=True), ('words', 'unless it is reached through QA, which CBL_GET_OS_INFO gets'))
    C['LKP-148'] = (mk_case('profile', profile=[]), ('plain', []))
    C['LKP-148b'] = (mk_case('profile', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-149'] = ((Scenario(), Scenario().st.item('D',1,2)), ('plain', []))  # different storage / file items no remark
    C['LKP-150'] = (mk_case('library', aname='QA', dname='QD', routine='MQGET', unknown_routine=True), ('words', 'unless it is reached through QA, which MQGET gets'))
    C['LKP-151'] = (mk_case('library', aname='QA', dname='QD', routine='MQGET', unknown_routine=True), ('words', 'unless it is reached through QA, which MQGET gets'))
    C['LKP-152'] = (mk_case('library', aname='QA', dname='QD', routine='CBLTDLI', unknown_routine=True), ('words', 'unless it is reached through QA, which CBLTDLI gets'))
    C['LKP-153'] = (mk_case('library', aname='QA', dname='QD', routine='MQGET', unknown_routine=True, length=1, size=1), ('words', 'unless it is reached through QA, which MQGET gets'))
    C['LKP-154'] = (mk_case('library', aname='QA', dname='QD', routine='CBLDCRPC', unknown_routine=True), ('words', 'unless it is reached through QA, which CBLDCRPC gets'))
    C['LKP-155'] = (mk_case('profile', aname='A', profile=[(1,'unknown','CBLTDLI')]), ('words', 'unless it is reached through A, which CBLTDLI gets'))
    C['LKP-156'] = (mk_case('profile', profile=[]), ('plain', []))
    C['LKP-159'] = ((Scenario(), Scenario().st.item('D',1,2)), ('plain', []))  # copies
    C['LKP-160'] = (mk_case('function', name='F'), ('words', 'unless it is reached through A, which F gets'))
    C['LKP-161'] = (mk_case('profile', profile=[]), ('plain', []))
    C['LKP-163'] = (mk_case('function', name='F'), ('words', 'unless it is reached through A, which F gets'))
    C['LKP-164'] = (mk_case('profile', profile=[]), ('plain', []))
    C['LKP-165'] = (mk_case('invoke', aname='A', as_instance=True, class_unknown=True, method='setValue'), ('words', 'unless it is reached through A, which the method "setValue" gets'))
    C['LKP-167'] = (mk_case('profile', profile=[(1,'unknown','T')]), ('words', 'unless it is reached through A, which T gets'))
    C['LKP-169'] = (mk_case('profile', profile=[]), ('plain', []))
    C['LKP-171'] = (mk_case('profile', profile=[(1,'unknown','INN')]), ('words', 'unless it is reached through A, which INN gets'))
    C['LKP-173'] = (mk_case('profile', profile=[]), ('plain', []))
    C['LKP-175'] = (mk_case('profile', profile=[(1,'unknown','INN')]), ('words', 'unless it is reached through A, which INN gets'))
    C['LKP-178'] = (mk_case('address', aname='QA', dname='QD', state='maybe'), ('words', 'unless it is reached through the address of QA'))
    C['LKP-180'] = (mk_case('invoke', aname='QA', dname='QD', method='go', class_unknown=True), ('words', 'unless it is reached through QA, which the method "go" gets'))
    C['LKP-182'] = (mk_case('invoke', as_instance=True, class_unknown=True, method='setValue'), ('words', 'unless it is reached through A, which the method "setValue" gets'))
    C['LKP-184'] = (mk_case('profile', profile=[]), ('plain', []))  # no remark of A: the method sets it
    C['LKP-199'] = (mk_case('profile', aname='A', profile=[]), ('plain', []))  # within: T stays; beyond case below no_remark
    C['LKP-199b'] = (mk_case('profile', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-201'] = (mk_case('library', aname='QA', dname='QD', routine='SQLNUL', length=None, size=1, pro_cobol=False), ('words', 'unless it is reached through QA, which SQLNUL gets'))
    C['LKP-201a'] = (mk_case('library', aname='QA', dname='QD', routine='SQLNUL', length=1, size=2), ('plain', []))
    C['LKP-203'] = (mk_case('library', aname='QA', dname='QD', routine='CBL_TOUPPER', name_in_item=True), ('words', 'unless it is reached through QA, which CBL_TOUPPER gets'))
    C['LKP-204'] = (mk_case('library', aname='QA', dname='QD', routine='MFU_ASSERT_FAIL', length=2, size=2), ('plain', []))
    C['LKP-204b'] = (mk_case('library', aname='QA', dname='QD', routine='MFU_ASSERT_FAIL', not_fit=True), ('words', 'unless it is reached through QA, which MFU_ASSERT_FAIL gets'))
    # New rows
    C['LKP-209'] = (mk_case('invoke', method='go', methods=[('go', [(1,'certain',None)])]), ('no_remark', []))
    C['LKP-209b'] = (mk_case('invoke', method='go', methods=[('go', [])]), ('plain', []))
    C['LKP-210'] = (mk_case('invoke', method='go', methods=[('go', [(1,'certain',None)])]), ('no_remark', []))
    C['LKP-210b'] = (mk_case('invoke', method='go', methods=[('go', [])]), ('plain', []))
    C['LKP-210c'] = (mk_case('invoke', method='go', missing_parent=True), ('words', 'unless it is reached through A, which the method "go" gets'))
    C['LKP-211'] = (mk_case('invoke', method='go', object_ref=True), ('words', 'unless it is reached through A, which the method "go" gets'))
    C['LKP-211b'] = (mk_case('invoke', method='go', methods=[('other', [(1,'certain',None)])]), ('plain', []))
    C['LKP-211c'] = (mk_case('invoke', method=None, methods=[('other', [(1,'certain',None)])]), ('no_remark', []))
    C['LKP-211d'] = (mk_case('invoke', method=None, methods=[('other', [])]), ('plain', []))
    C['LKP-212'] = (mk_case('section', param_len=2, direct_uses=[(0,2)], inner=[]), ('no_remark', []))
    C['LKP-212b'] = (mk_case('section', param_len=1, direct_uses=[(0,1)], inner=[]), ('plain', []))
    C['LKP-213'] = (mk_case('section', key='s1', param_len=1, inner=[
        {'item_off':0,'item_len':1,'way':{'kind':'section','key':'s2','param_len':1,'inner':[{'item_off':0,'item_len':1,'way':{'kind':'profile','profile':[(1,'unknown','T')]}}]}}]), ('words', 'unless it is reached through A, which T gets'))
    C['LKP-214'] = (mk_case('profile', profile=[(1,'unknown','T')]), ('words', 'unless it is reached through A, which T gets'))
    C['LKP-215'] = (mk_case('profile', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-216'] = (mk_case('profile', profile=[(1,'unknown','T')]), ('words', 'unless it is reached through A, which T gets'))
    C['LKP-217'] = (mk_case('profile', profile=[(1,'unknown','INN')]), ('words', 'unless it is reached through A, which INN gets'))
    C['LKP-218'] = (mk_case('profile', profile=[(1,'certain',None)]), ('no_remark', []))
    C['LKP-219'] = (mk_case('library', aname='QA', dname='QD', routine='SQLADR', pro_cobol=False), ('words', 'unless it is reached through QA, which SQLADR gets'))
    C['LKP-220'] = (mk_case('invoke', as_instance=True, methods=[('setValue', [])], instance_size=2), ('no_remark', []))
    C['LKP-220b'] = (mk_case('invoke', as_instance=True, methods=[('setValue', [])], instance_size=1), ('plain', []))
    C['LKP-221'] = (mk_case('address', passed_unknown=True), ('words', 'unless it is reached through the address of A'))
    C['LKP-221b'] = (mk_case('address', state='certain'), ('no_remark', []))
    C['LKP-222'] = (mk_case('profile', profile=[]), ('plain', []))
    return C

def skew_multi():
    s = Scenario()
    A = s.st.item('A', 0, 1); D = s.st.item('D', 1, 2)
    s.way(A, 'profile', profile=[(1,'unknown','T')])
    s.way(A, 'profile', profile=[(1,'unknown','U')])
    return s, D

def mk_three(n1, n2, n3):
    s = Scenario(); A = s.st.item('A',0,1); D = s.st.item('D',1,2)
    for n in (n1,n2,n3): s.way(A,'profile',profile=[(1,'unknown',n)])
    return s, D

def mk_two_items():
    s = Scenario(); A = s.st.item('A',0,1); B = s.st.item('B',1,2); D = s.st.item('D',2,3)
    s.way(A,'profile',profile=[(1,'unknown','T')]); s.way(B,'profile',profile=[(1,'unknown','U')])
    return s, D

def mk_same_prog_two_args():
    s = Scenario(); A = s.st.item('A',0,1); B = s.st.item('B',1,2); D = s.st.item('D',2,3)
    # one CALL 'U' USING B A: two ways in order B then A, same receiver U
    s.way(B,'profile',profile=[(1,'unknown','U')]); s.way(A,'profile',profile=[(1,'unknown','U')])
    return s, D

def mk_two_items_address(state):
    s,D = mk_two_items(); s.way(s.st.item('A',0,1),'address',state=state)
    return s, D

def mk_before():
    s = Scenario()
    A = s.st.item('A', 0, 1); B = s.st.item('B', 1, 2); D = s.st.item('D', 2, 3)
    # A is before B and given a value; B is given to T (unknown) -> A has no way
    s.way(B, 'profile', profile=[(1,'unknown','T')])
    return s, A  # D unused for this check: we evaluate on A

if __name__ == '__main__':
    cases = build()
    import sys
    ok = True
    for cid in sorted(cases):
        (s, D), exp = cases[cid]
        if cid == 'LKP-135':
            D = s.st.item('A', 0, 1)
        got = s.evaluate(D)
        good = (got[0] == exp[0] and (got[0] != 'words' or got[1] == exp[1]))
        ok &= good
        print('%s rule=%s%s expected=%s%s %s' % (cid, got[0], (' ' + got[1]) if got[0]=='words' else '', exp[0], (' ' + exp[1]) if exp[0]=='words' else '', 'OK' if good else 'MISMATCH'))
    print('model:', 'all ok' if ok else 'FAILED')
