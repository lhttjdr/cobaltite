#!/usr/bin/env python3
"""T1144: the rule of the design against the pages, as a model.
pages(): every outcome which the pages allow (order within one simple condition is not told: both orders).
design(): the rule of design/mf-user-functions.md, "Conditions": ('refused', why), ('stops', why) or ('runs', outcome).
Law: where the design runs, the pages allow this outcome and no other. A refusal of a statement with one outcome is counted by its reason.
Expressions: int | 'X' | ('+', e, e) | ('f', NAME, (var, ...)).   Relation: (subject or None, op or None, object).
IF: ('or', [('and', [rel, ...]), ...]).
EVALUATE: (subjects, whens); subject: ('v', e) | ('c', cond) | ('t', bool); object: ('v', e) | ('any',) | ('p', cond) | ('c', cond) | ('range', e, e)."""
import os, random, sys
MUT = os.environ.get('MUT', '')          # drops one condition of the rule: the law has to fail
PURE = {'SAME', 'ADDUP', 'HALF'}
class Stop(Exception): pass
class Refused(Exception): pass
class S:
    def __init__(s, env): s.env = dict(env); s.out = []
def call(s, f):
    _, n, a = f
    if n == 'SAME': return s.env[a[0]]
    if n == 'HALF': return s.env[a[0]] / 2
    if n == 'ADDUP': return s.env[a[0]] + s.env[a[1]]
    if n == 'SHOW': s.out.append(('SHOW', s.env[a[0]])); return s.env[a[0]]
    if n == 'CHANGE': s.env[a[0]] = 3; s.out.append(('CHANGE',)); return 7
    if n == 'COUNT': s.env['#'] = s.env.get('#', 0) + 1; return s.env['#']
def is_f(e): return isinstance(e, tuple) and e[0] == 'f'
def funs(e):
    if is_f(e): return [e]
    return [f for x in e[1:] for f in funs(x)] if isinstance(e, tuple) and e[0] == '+' else []
def reads(e, but=None):
    if e is but or e is None: return set()
    if isinstance(e, str): return {e}
    if is_f(e): return set(e[2])
    return set().union(*[reads(x, but) for x in e[1:]]) if isinstance(e, tuple) else set()
def ev(s, e, held=None):
    if held and id(e) in held: return held[id(e)]
    if isinstance(e, str): return s.env[e]
    if is_f(e): return call(s, e)
    if isinstance(e, tuple): return ev(s, e[1], held) + ev(s, e[2], held)
    return e
OP = {'=': lambda a, b: a == b, '>': lambda a, b: a > b, '<': lambda a, b: a < b}
def pair(s, a, b, choose):
    """The two operands of one simple condition: which one first is not told."""
    fa, fb = funs(a), funs(b)
    matters = any(impure(f) and (reach(f, reads(b)) or any(map(impure, fb))) for f in fa) or any(impure(f) and reach(f, reads(a)) for f in fb)
    if not matters or choose(2) == 0: x = ev(s, a); y = ev(s, b)
    else: y = ev(s, b); x = ev(s, a)
    return x, y
def expand(cond, subject=None):
    out = []; op = None
    for ands in cond[1]:
        row = []
        for sub, o, obj in ands[1]:
            left = sub is None
            if sub is not None: subject = sub
            if o is not None: op = o
            row.append((subject, op, obj, left))
        out.append(row)
    return out
def page_cond(s, cond, choose, subject=None):
    for row in expand(cond, subject):
        ok = True
        for a, op, b, _ in row:
            x, y = pair(s, a, b, choose)
            if not OP[op](x, y): ok = False; break
        if ok: return True
    return False
# -- the pages ---------------------------------------------------------------
def r1(s, st, choose):           # HRLHLHPDF903: each value once, in order; conditions and partial expressions (general rule 4) when they are needed
    subs, whens = st; val = []
    for i, x in enumerate(subs):
        if x[0] == 'v': val.append(None if all(w[i][0] == 'p' for w in whens) else ev(s, x[1]))
        elif x[0] == 'c': val.append(page_cond(s, x[1], choose))
        else: val.append(x[1])
    hit = None
    for k, w in enumerate(whens):
        ok = True
        for i, o in enumerate(w):
            need = ok and hit is None
            if o[0] == 'any': continue
            if o[0] == 'v': m = ev(s, o[1]) == val[i]
            elif o[0] == 'range':
                lo = ev(s, o[1]); hi = ev(s, o[2]); m = lo <= val[i] <= hi
            elif not need: continue
            elif o[0] == 'p': m = page_cond(s, o[1], choose, subs[i][1])
            else: m = page_cond(s, o[1], choose) == val[i]
            ok = ok and m
        if ok and hit is None: hit = k
    return hit
def r2(s, st, choose, early=False):   # vir1742952952903: a series of IF ... ELSE IF, the subject derived separately for each WHEN
    """early: what of the subjects has a function gets its value at the start of the WHEN; else each is derived where it is compared (pbj1742953047391)."""
    subs, whens = st
    for k, w in enumerate(whens):
        val = {}
        def derive(i):
            x = subs[i]
            return x[1] if x[0] == 't' else page_cond(s, x[1], choose) if x[0] == 'c' else ev(s, x[1])
        if early:
            for i, x in enumerate(subs):
                if x[0] == 'c' or x[0] == 'v' and funs(x[1]) and w[i][0] != 'p': val[i] = derive(i)
        ok = True
        for i, o in enumerate(w):
            if o[0] == 'any':
                if i not in val and subs[i][0] != 't': derive(i)
                continue
            if o[0] in ('v', 'range'):
                hi = o[2] if o[0] == 'range' else o[1]
                if i in val: x = val[i]; y = ev(s, hi)
                else: x, y = pair(s, subs[i][1], hi, choose)
                m = o[1] <= x <= y if o[0] == 'range' else x == y
            elif o[0] == 'p': m = page_cond(s, o[1], choose, subs[i][1])
            else:
                v = val[i] if i in val else derive(i)
                m = page_cond(s, o[1], choose) == v
            if not m: ok = False; break
        if ok: return k
    return None
def outcomes(run, env):
    out = set(); todo = [()]
    while todo:
        path = todo.pop(); used = []
        def choose(n):
            c = path[len(used)] if len(used) < len(path) else 0
            used.append(c); return c
        s = S(env); r = run(s, choose); out.add((r, tuple(s.out), tuple(sorted(s.env.items()))))
        for j in range(len(path), len(used)): todo.append(tuple(used[:j]) + (1,))
    return out
def pages(st, env):
    if st[0] == 'if': return outcomes(lambda s, c: page_cond(s, st[1], c), env)
    return outcomes(lambda s, c: r1(s, st[1:], c), env) | outcomes(lambda s, c: r2(s, st[1:], c), env) | outcomes(lambda s, c: r2(s, st[1:], c, True), env)
# -- the design ----------------------------------------------------------------
def impure(f): return f[1] not in PURE
def reach(f, names): return bool(set(f[2]) & names)
def beside(f, own, outside=()):
    """MUF-278: in the written simple condition for every function; what is outside of it only for one which does more than compute."""
    names = set().union(set(), *[reads(e, f) for e in own])
    if reach(f, names): raise Refused('278')
    names = set().union(set(), *[reads(e) for e in outside])
    if impure(f) and reach(f, names): raise Refused('278 outside')
def check_cond(cond, subject=None, also=()):
    for row in expand(cond, subject):
        for a, op, b, left in row:
            fa, fb = funs(a), funs(b)
            if left:
                if MUT != 'leaf-two' and fa and fb and impure(fa[0]) and impure(fb[0]): raise Refused('277')
                for f in fa: beside(f, [], [x for x in [b, *([a] if a is not f else [])] if x is not f] + list(also))
                for f in fb: beside(f, [b], also if MUT == 'leaf-outside' else [a, *also])
            else:
                if len(fa + fb) > 1: raise Refused('277')
                for f in fa + fb: beside(f, [a, b], also)
def cond_exprs(c, sub=None): return [e for row in expand(c, sub) for r in row for e in (r[0], r[2]) if e is not None]
def exprs(x):
    if x[0] == 'v': return [x[1]]
    if x[0] == 'range': return [x[1], x[2]]
    return cond_exprs(x[1]) if x[0] in ('c', 'p') else []
def design_cond(s, cond, subject=None, held=None):
    keep = dict(held or {})
    for row in expand(cond, subject):
        ok = True
        for a, op, b, left in row:
            h = keep if MUT == 'left-out-once' else dict(held or {})
            for f in funs(a) + funs(b):
                if id(f) not in h: h[id(f)] = call(s, f)
            if not OP[op](ev(s, a, h), ev(s, b, h)): ok = False; break
        if ok: return True
    return False
def design_static(st):
    subs, whens = st; n = len(whens)
    partial = [x[0] == 'v' and all(w[i][0] == 'p' for w in whens) for i, x in enumerate(subs)]
    fs = [[f for e in exprs(x) for f in funs(e)] for x in subs]
    for i, x in enumerate(subs):
        if x[0] == 'c': check_cond(x[1])
        if x[0] == 'v':
            if len(fs[i]) > 1: raise Refused('277')
            for f in fs[i]: beside(f, [x[1]])
        if not partial[i]:
            others = [e for y in subs[:i] for e in exprs(y)] + [e for o in whens[0][:i + 1] for e in exprs(o)]
            for f in fs[i]: beside(f, [], [] if MUT == 'subject-outside' else others)
            if MUT != 'both-ways' and x[0] == 'v' and any(map(impure, fs[i])) and whens[0][i][0] == 'p': raise Refused('083 mixed')
    for k, w in enumerate(whens):
        for i, o in enumerate(w):
            behind = subs if k + 1 < n else subs[i + 1:]
            again = [] if MUT == 'object-outside' else [e for y in behind for e in exprs(y)]
            here = [f for e in exprs(o) for f in funs(e)] + (fs[i] if partial[i] else [])
            if MUT != 'two-functions' and k == 0 and any(map(impure, here)) and any(impure(f) for j in range(i, len(subs)) if not partial[j] for f in fs[j]): raise Refused('277')
            if o[0] in ('v', 'range'):
                fo = [f for e in exprs(o) for f in funs(e)]
                if len(fo) > 1: raise Refused('277')
                for f in fo: beside(f, exprs(o), again + ([] if MUT == 'own-subject' else exprs(subs[i])))
            elif o[0] == 'c': check_cond(o[1], None, again)
            elif o[0] == 'p':
                rest = [e for y in behind if y is not subs[i] for e in exprs(y)]
                check_cond(o[1], subs[i][1], rest)
                for f in [f for e in cond_exprs(o[1], 0) for f in funs(e)]: beside(f, [], again)
    return partial, fs
def design_eval(s, st, info):
    partial, fs = info; subs, whens = st; n = len(whens); held = {}; flag = {}
    for i, x in enumerate(subs):
        if x[0] == 'v' and not partial[i]:
            for f in fs[i]: held[id(f)] = call(s, f)
        if x[0] == 'c': flag[i] = design_cond(s, x[1])
        if x[0] == 't': flag[i] = x[1]
    late = lambda o: o[0] in ('v', 'range') and any(impure(f) for e in exprs(o) for f in funs(e))
    for k, w in enumerate(whens):
        if MUT != 'second-when' and k == 1 and any(impure(f) for i in range(len(subs)) if not partial[i] for f in fs[i]): raise Stop('083')
        ok = True
        for i, o in enumerate(w):
            if o[0] == 'any': continue
            if o[0] in ('v', 'range'):
                h = dict(held)
                for e in exprs(o):
                    for f in funs(e): h[id(f)] = call(s, f)
                x = ev(s, subs[i][1], h)
                m = ev(s, o[1], h) <= x <= ev(s, o[2], h) if o[0] == 'range' else x == ev(s, o[1], h)
            elif o[0] == 'p': m = design_cond(s, o[1], subs[i][1], None if partial[i] else held)
            else: m = design_cond(s, o[1]) == flag[i]
            if not m:
                if MUT != 'no-match' and any(late(q) for q in w[i + 1:]) or MUT != 'no-match' and any(impure(f) for j in range(i + 1, len(subs)) if not partial[j] for f in fs[j]): raise Stop('287 same WHEN')
                ok = False; break
        if ok:
            if MUT != 'matched' and any(late(o) for v in whens[k + 1:] for o in v): raise Stop('287')
            return k
    return None
def design(st, env):
    s = S(env)
    try:
        if st[0] == 'if': check_cond(st[1]); r = design_cond(s, st[1])
        else: info = design_static(st[1:]); r = design_eval(s, st[1:], info)
    except Refused as e: return ('refused', str(e))
    except Stop as e: return ('stops', str(e))
    return ('runs', (r, tuple(s.out), tuple(sorted(s.env.items()))))
# -- random statements ------------------------------------------------------------
def rnd(seed, count):
    R = random.Random(seed); V = ['A', 'X', 'Y']
    def fun(): 
        n = R.choice(['SAME', 'ADDUP', 'HALF', 'SHOW', 'SHOW', 'CHANGE', 'CHANGE', 'COUNT'])
        return ('f', n, () if n == 'COUNT' else tuple(R.choice(V) for _ in range(2 if n == 'ADDUP' else 1)))
    def e(p): 
        r = R.random()
        if r < p: return fun()
        if r < p + .08: return ('+', fun(), R.choice(V + [1]))
        return R.choice(V) if R.random() < .5 else R.choice([0, 1, 2, 3, 5, 7])
    def cond(partial=False, p=.35):
        rows = []; first = True
        for _ in range(R.choice([1, 1, 2])):
            ands = []
            for _ in range(R.choice([1, 1, 2])):
                if first and partial: ands.append((None, R.choice('=><'), e(p)))
                elif first or R.random() < .45: ands.append((e(p), R.choice('=><'), e(p)))
                else: ands.append((None, R.choice(['=', '>', None]), e(p)))
                first = False
            rows.append(('and', ands))
        return ('or', rows)
    for _ in range(count):
        env = {v: R.choice([0, 1, 3, 5]) for v in V}
        if R.random() < .3: yield ('if', cond()), env; continue
        kinds = [R.choice('vvvct') for _ in range(R.choice([1, 1, 2]))]; subs = []
        for t in kinds: subs.append(('v', e(.4)) if t == 'v' else ('c', cond()) if t == 'c' else ('t', R.random() < .7))
        whens = []
        for _ in range(R.choice([1, 2, 2, 3])):
            w = []
            for t in kinds:
                if R.random() < .08: w.append(('any',))
                elif t == 'v': w.append(R.choice([('v', e(.3)), ('v', e(.3)), ('p', cond(True)), ('range', R.choice([0, 1]), e(.3))]))
                else: w.append(('c', cond()))
            whens.append(w)
        yield ('evaluate', subs, whens), env
if __name__ == '__main__':
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 200000; tally = {}; bad = 0
    for st, env in rnd(int(sys.argv[2]) if len(sys.argv) > 2 else 1144, count):
        d = design(st, env); p = pages(st, env); one = len(p) == 1
        if d[0] == 'runs' and p != {d[1]}:
            bad += 1
            if bad <= 6: print('AGAINST THE PAGES', st, env, '\n   design', d, '\n   pages', p)
        key = (st[0], d[0], d[1] if d[0] != 'runs' else '', 'one outcome' if one else 'pages differ')
        tally[key] = tally.get(key, 0) + 1
    for k in sorted(tally): print(f'{tally[k]:8}', *k)
    print(f'{count} statements, {bad} run with an outcome which the pages do not agree on'); sys.exit(bad > 0)
