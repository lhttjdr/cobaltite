#!/usr/bin/env python3
"""T1339: the rule of the design as a model, over abstract statements. Three things are compared for each statement:
  rule   what the design refuses (operands, two that do more, links), asked as the design writes it: per activation, own and outside
  seen   whether two orders of evaluation differ, by executing the statement in EVERY order of its operands and activations
A statement which the rule takes and whose orders differ is a fault ("a value without a word"). One which the rule refuses though no
order differs is counted, by reason, as the price of asking the source and not the run. Usage: rule.py [n] [seed]"""
import itertools, os, random, sys
MUT = os.environ.get('MUT', '')   # a condition of the rule which is left out: see controls below
ITEMS = ['X', 'Y', 'K', 'K2']
# name: (parameters, what it does: list of steps, functions inside: list of (name, arguments of its own items))
# steps: ('compute',) result = sum of the parameters; ('set', i) parameter i += 1; ('show',) a line; ('inner', name, args)
F = {'ONE': (1, [('compute',)]), 'PUREF': (2, [('compute',)]), 'BUMP': (2, [('compute',), ('set', 1)]), 'CHANGE': (1, [('set', 0), ('compute',)]), 'SHOW': (1, [('show',), ('compute',)]),
     'VIA': (1, [('inner', 'PUREF', ['VIA.W'])]), 'VIAB': (1, [('inner', 'BUMP', ['VIAB.W'])]), 'GIVER': (1, [('inner', 'PUREF', ['GIVER.W', 'GIVER.W'])])}
def computes_only(f): return all(s[0] == 'compute' or s[0] == 'inner' and computes_only(s[1]) for s in F[f][1])
def links(f, args):
    """(kept, given) of a reference: parameters left out, and given with the item, of f and of what f refers to."""
    kept = {(f, q) for q in range(len(args), F[f][0])}; given = {(f, q): a for q, a in enumerate(args)}
    for s in F[f][1]:
        if s[0] == 'inner' and MUT != 'inner':
            k, g = links(s[1], s[2]); kept |= k; given.update(g)
    return kept, given
def all_references(program):
    for st in program:
        for o in st:
            if isinstance(o, tuple):
                yield o
                for s in F[o[0]][1]:
                    if s[0] == 'inner': yield (s[1], s[2])
def refused(statement, program, sticky=True):
    refs = [o for o in statement if isinstance(o, tuple)]; more = [r for r in refs if not computes_only(r[0])]
    if len(more) > 1 and MUT != 'two': return 'two'
    left_out = {(f, q) for f, a in all_references(program) for q in range(len(a), F[f][0])}
    by_unit = {}
    for f, a in all_references(program):
        if (f, a) in [r for st in program for r in st if isinstance(r, tuple)]:
            for q, x in enumerate(a): by_unit.setdefault((f, q), set()).add(x)
    def storage(r): return {i for l in links(*r)[0] for i in by_unit.get(l, ())}
    for i, o in enumerate(statement):
        if not isinstance(o, tuple): continue
        f, args = o; kept, given = links(f, args)
        beside = [p for j, p in enumerate(statement) if j != i]
        if not computes_only(f) and MUT != 'operand':
            reach = set(args) | (storage(o) if sticky else set())
            for p in beside:
                if isinstance(p, tuple):
                    if set(p[1]) & reach: return 'operand'
                    if sticky and MUT != 'kept' and storage(p) & reach: return 'kept'
                elif p in reach: return 'operand'
        if sticky:
            for p in beside:
                if isinstance(p, tuple):
                    k, g = links(*p)
                    if k & set(given) and MUT != 'link': return 'link'
                    if MUT != 'two links' and any(l in g and g[l] != given[l] and l in left_out for l in given): return 'two links'
    return None
def run(statement, order, items, link, lines):
    """Executes the operands in `order`; gives the values. Links and items are changed."""
    def call(f, args):
        if 'nosticky' in sys.argv: link.clear()
        for q, a in enumerate(args): link[(f, q)] = a
        place = lambda q: link.get((f, q)); out = 0
        for s in F[f][1]:
            if s[0] == 'show': lines.append(items[place(0)])
            elif s[0] == 'set':
                if place(s[1]) is None: raise KeyError
                items[place(s[1])] += 1
            elif s[0] == 'inner': out = call(s[1], s[2])
            else:
                if any(place(q) is None for q in range(F[f][0])): raise KeyError
                out = sum(items[place(q)] * (q + 1) for q in range(F[f][0]))
        return out
    values = [None] * len(statement)
    for i in order:
        o = statement[i]
        values[i] = call(o[0], list(o[1])) if isinstance(o, tuple) else items[o]
    return tuple(values)
def differs(program):
    """The first statement whose orders differ, by its values, what it leaves behind that a later statement shows, or its lines."""
    def go(at, items, link):
        """All results of the statements from `at` on, over every order."""
        if at == len(program): return {()}
        out = set()
        for order in itertools.permutations(range(len(program[at]))):
            i2, l2, lines = dict(items), dict(link), []
            try: v = run(program[at], order, i2, l2, lines)
            except KeyError: out.add((('error', at),)); continue
            for rest in go(at + 1, i2, l2): out.add(((v, tuple(lines)),) + rest)
        return out
    items = dict(X=12, Y=30, K=4, K2=50, **{'VIA.W': 100, 'VIAB.W': 100, 'GIVER.W': 100})
    return len(go(0, items, {})) > 1
def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 200000; r = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
    def reference():
        f = r.choice(list(F)); most = F[f][0]
        if 'nosticky' in sys.argv and f in ('VIA', 'VIAB'): f, most = 'ONE', 1
        return (f, tuple(r.choice(ITEMS) for _ in range(r.choice([most, most, most if 'nosticky' in sys.argv else 1]))))
    def statement(): return [r.choice(ITEMS) if r.random() < .35 else reference() for _ in range(r.choice([1, 2, 2, 3]))]
    faults = taken = 0; price = {}; right = {}
    for _ in range(n):
        program = [statement() for _ in range(3)]
        why = next((w for w in (refused(s, program, 'nosticky' not in sys.argv) for s in program) if w), None); d = differs(program)
        if why is None:
            taken += 1
            if d:
                faults += 1
                if faults < 6: print('FAULT', program)
        elif d: right[why] = right.get(why, 0) + 1
        else: price[why] = price.get(why, 0) + 1
    print(f'{n} programs, seed {sys.argv[2] if len(sys.argv) > 2 else 1}: {taken} taken, of them {faults} whose orders differ; refused and orders differ: {right}; refused though no order differs: {price}')
    sys.exit(bool(faults))
if __name__ == '__main__': main()
