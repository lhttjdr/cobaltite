"""A model of rule 2b (SET), run on the real IR of the probes (ir.log). It carries the IR out and asks the pairs as the design says."""
import re, sys
MUT = sys.argv[2] if len(sys.argv) > 2 else ''
PL = r"[A-Z][A-Z0-9 -]*?(?:\([^()]*(?:\([^()]*\))?[^()]*\))?[@#](?:[pb]\d+:|o\d+:)?\d+\+\d+"
class Stop(Exception): pass
def load(path):
    out, cur = {}, None
    for l in open(path):
        l = l.rstrip('\n')
        if l.startswith('@@@ '): cur = tuple(l[4:].split()); out[cur] = []
        elif cur and not l.startswith(('pool-run', 'What the')): out[cur].append(l)
    return out
def programs(lines):
    ps, p, b = [], None, None
    for l in lines:
        m = re.match(r'PROGRAM (\S+?)\((.*)\)\s+\((\d+) bytes', l)
        if m: p = {'name': m[1], 'size': int(m[3]), 'blocks': {}}; ps.append(p); continue
        m = re.match(r'(\d+):$', l)
        if m: b = p['blocks'].setdefault(int(m[1]), []); continue
        if l.startswith('    ') and p: b.append(l.strip())
    return ps
def split(t):
    m = re.match(r"(.*?)(\((.*)\))?([@#])((?:[pbo]\d+:)?)(\d+)\+(\d+)$", t)
    return {'text': t, 'name': m[1].strip(), 'sub': m[3], 'area': m[5].rstrip(':') or 'own', 'at': int(m[6]), 'size': int(m[7])}
class M:
    def __init__(s, ps, family, level):
        s.ps, s.f, s.level = ps, family, level; s.mem = bytearray(4000); s.next = 100; s.base = {}; s.shown = []; s.warned = {}; s.asked = 0; s.depth = 0
        s.reg = {}
        for p in ps:
            text = ' '.join(sum(p['blocks'].values(), []))
            for m in re.finditer(r'ADDRESS OF [A-Z0-9-]+@\d+\+4', text): s.reg.setdefault(p['name'], []).append(split(m[0]))
        for p in ps: s.base[p['name']] = s.next; s.next += p['size'] + 20
    def given(s, p):
        text = ' '.join(sum(p['blocks'].values(), [])); g = []
        for m in re.finditer(r'address of (' + PL + ')', text): g.append(split(m[1]))
        for m in re.finditer(r'call "[^"]*" \((.*?)\), then', text): g += [split(x) for x in re.findall(PL, m[1])]
        return [(x['at'], x['at'] + x['size']) for x in g if x['area'] == 'own']
    def number(s, q, fr): return None if not q['sub'] else int(q['sub']) if q['sub'].isdigit() else s.val(q['sub'], fr)
    def start(s, q, fr, held=None):
        p = fr
        if q['area'] == 'own': b = s.base[p['p']['name']]
        elif q['area'][0] == 'p': b = p['args'][int(q['area'][1:])]
        elif q['area'][0] == 'o': b = s.base[s.ps[0]['name']]
        else:
            b = s.get(s.start(s.reg[p['p']['name']][0], fr), 4)
            if b == 0: return None
        n = 1
        if q['sub']:
            n = held if held is not None else s.number(q, fr)
            if not 1 <= n <= 9: return None
        return b + q['at'] + (n - 1) * q['size']
    def get(s, a, n): return int.from_bytes(s.mem[a:a+n], 'little', signed=True) if n > 1 else (s.mem[a] - 48 if s.mem[a] else 0)
    def put(s, a, n, v): s.mem[a:a+n] = v.to_bytes(n, 'little', signed=True) if n > 1 else bytes([48 + v % 10])
    def val(s, e, fr):
        e = e.strip()
        if re.fullmatch(r'-?\d+', e): return int(e)
        m = re.fullmatch(r'\((.*) ([+-])\[[^]]*\] (.*)\)', e)
        if m: a, b = s.val(m[1], fr), s.val(m[3], fr); return a + b if m[2] == '+' else a - b
        q = split(e); a = s.start(q, fr)
        if a is None: raise Stop('no place ' + q['name'])
        return s.get(a, q['size'])
    # ---- the rule
    def pairs(s, op, fr):
        kind, to, sent, items = op
        out = []
        for t in to:
            for r in items:
                a, b = split(r), split(t)
                same = a['name'] == b['name'] and a['area'] == b['area'] and a['at'] == b['at'] and a['size'] == b['size']
                if r == t and MUT != 'equal': continue
                if a['name'] in s.indexes: same = False   # an index-name has no data description entry (`Place::item` is None)
                if same and s.f == 'MF' and kind != 'by' and MUT != 'entry': continue
                if a['area'] == b['area']:
                    ra, rb = [(x['at'] + (int(x['sub']) - 1) * x['size'], 1) if x['sub'] and x['sub'].isdigit() else (x['at'], 3 if x['sub'] else 1) for x in (a, b)]
                    if not (ra[0] < rb[0] + rb[1] * b['size'] and rb[0] < ra[0] + ra[1] * a['size']): continue
                else:
                    if a['area'] == 'own' and b['area'] == 'own': continue
                    g = s.given(fr['p'])
                    reached = lambda x: x['area'] != 'own' or any(x['at'] < e and f < x['at'] + x['size'] for f, e in g)
                    if MUT != 'possible' and not (reached(a) and reached(b)): continue
                out.append((r, t, 'itself' if same and kind != 'by' and MUT != 'itself' else 'nothing'))
        return out
    def ask(s, pr, fr, first=None, held=None):
        a, b = split(pr[0]), split(pr[1]); x = s.start(a, fr) if first is None else first; y = s.start(b, fr, held); s.asked += 1
        if x is None or y is None: return
        if x < y + b['size'] and y < x + a['size'] and not (pr[2] == 'itself' and (x, a['size']) == (y, b['size'])):
            t = f"SET with {a['name']} and {b['name']}"
            if s.level: raise Stop(t)
            s.warned[t] = s.warned.get(t, 0) + 1
    def parse(s, l):
        m = re.fullmatch(r'point (' + PL + r'(?:,? ' + PL + r')*) to (.*)', l)
        if m:
            at = m[2]; m2 = re.fullmatch((r'(?:outermost )?' if MUT == 'outermost' else '') + r'program (' + PL + ')', at)
            items = [at] if re.fullmatch(PL, at) else [m2[1]] if m2 else [re.sub('^address of ', '', at)] if MUT == 'of' and at.startswith('address of ') else []
            return ('point', re.findall(PL, m[1]), at, items)
        m = re.fullmatch(r'point (' + PL + ') by (.*)', l)
        if m: return ('by', [m[1]], m[2], re.findall(PL, m[2]))
        m = re.fullmatch(r'set object (' + PL + ') to (.*)', l)
        if m: return ('object', [m[1]], m[2], [m[2]] if m[2] != 'null' else [])
        m = re.fullmatch('(' + PL + r') = (.*)', l)
        if m: return ('compute', [m[1]], m[2], re.findall(r'(?<![A-Z(])' + PL, m[2]) if m[2].startswith('(') else ([m[2]] if not m[2].lstrip('-').isdigit() else []))
    def sender(s, op):
        m = re.fullmatch(r'\(.* [+-]\[[^]]*\] (.*)\)', op[2]); return m[1] if m else op[2]
    def run(s, p, args=()):
        s.depth += 1; fr = {'p': p, 'args': args}; b = 0
        if s.depth > 5: raise Stop('deep')
        while True:
            ops = p['blocks'][b]; i = 0
            while i < len(ops):
                l = ops[i]
                m = re.fullmatch(r'value = (\d+); (' + PL + r') = .*', l)
                if m:
                    q = split(m[2]); a = s.start(q, fr); s.put(a, q['size'], s.get(a, q['size']) + int(m[1])); i += 1; continue
                op = s.parse(l)
                if op and not (op[0] == 'compute' and p.get('arith')):
                    # one statement: the operations in a row with one sender
                    group = [op]
                    while i + len(group) < len(ops) and (o := s.parse(ops[i + len(group)])) and s.sender(o) == s.sender(op) and re.search(PL, s.sender(o)): group.append(o)
                    # What is found once, before the first receiver: the sender, and the subscripts of receivers by format
                    many = sum(len(o[1]) for o in group) > 1
                    sender = s.sender(op); plain = re.fullmatch(PL, sender)
                    once = many and plain and MUT != 'sender'
                    at_start = s.start(split(sender), fr) if once else None
                    val = s.get(at_start, split(sender)['size']) if once and at_start is not None else None
                    first_step = lambda o: MUT != 'formats' and (o[0] == 'object' or o[0] == 'point' and s.f == 'IBM')
                    # `hold` as the code has it: it holds where an earlier receiver MAY change the subscript, and `can_share` of held.rs says
                    # may for each item of LINKAGE beside each other item. A register has no item, and so none.
                    def may(u, v):
                        if u['area'] == v['area']: return u['at'] < v['at'] + v['size'] and v['at'] < u['at'] + u['size']
                        return not (u['area'] == v['area'] == 'own') and not any(x['name'].startswith('ADDRESS OF') for x in (u, v))
                    held, earlier = {}, []
                    for n, o in enumerate(group):
                        for k, x in enumerate(o[1]):
                            on = [split(u) for u in re.findall(PL, split(x)['sub'] or '')]; prior = [split(v) for v in earlier + o[1][:k]]
                            moves = s.f == 'IBM' and o[0] == 'point' and any(v['name'].startswith('ADDRESS OF') for v in prior) and (split(x)['area'][0] == 'b' or any(u['area'][0] == 'b' for u in on))
                            if MUT == 'all-first' or first_step(o) and any(may(u, v) for u in on for v in prior) and not (moves and MUT != 'hold-moved'): held[n, k] = s.number(split(x), fr)
                        earlier += o[1]
                    early, late, before = [], {}, []
                    for n, o in enumerate(group):
                        for pr in s.pairs(o, fr):
                            k = o[1].index(pr[1]); prior = before + o[1][:k]
                            first = at_start if pr[0] == sender else None
                            subs = split(pr[1])['sub'] or ''
                            on = [split(x) for x in re.findall(PL, subs)] if (n, k) not in held else []
                            moved = [s.reg[p['name']][0]] if split(pr[1])['area'][0] == 'b' or re.search(r'[@#]b', subs) else []
                            if MUT != 'register': on += moved
                            if s.f == 'IBM' and o[0] == 'point' and MUT not in ('no-drop', 'register') and any(split(x)['text'] == r['text'] for r in moved for x in prior): continue
                            if not once: on += [split(x) for x in re.findall(PL, split(pr[0])['sub'] or '')]
                            is_late = any(u['area'] == v['area'] and u['at'] < v['at'] + v['size'] and v['at'] < u['at'] + u['size'] for u in on for v in map(split, prior))
                            (late.setdefault((n, k), []) if is_late and MUT != 'late' else early).append((pr, first, held.get((n, k))))
                        before += o[1]
                    if MUT == 'receivers':
                        ts = [t for o in group for t in o[1]]
                        early += [((x, y, 'nothing'), None, None) for j, y in enumerate(ts) for x in ts[:j]]
                    for pr, f, h in early: s.ask(pr, fr, f, h)
                    for n, o in enumerate(group):
                        if o[0] in ('point', 'object'):
                            at = o[2]
                            v = 0 if at == 'null' else s.start(split(re.sub('^address of ', '', at)), fr) if at.startswith('address of ') else 7 if 'program ' in at else val if val is not None else s.val(at, fr)
                        elif val is not None and o[2] == sender: v = val
                        else: v = s.val(o[2], fr)
                        for k, t in enumerate(o[1]):
                            for pr, f, h in late.get((n, k), []): s.ask(pr, fr, f, h)
                            q = split(t); a = s.start(q, fr, held.get((n, k)))
                            if a is None: raise Stop('no place ' + q['name'])
                            s.put(a, q['size'], v if o[0] != 'by' else s.get(a, 4) + v)
                    i += len(group); continue
                i += 1
                m = re.match(r'(' + PL + r') := (.*)', l)
                if m:
                    q = split(m[1]); 
                    if re.fullmatch(r'\d+', m[2]): s.put(s.start(q, fr), q['size'], int(m[2]))
                    continue
                if l.startswith('display'):
                    parts = [x.strip() for x in l[8:].split(', ')]
                    s.shown.append(''.join(x[1:-1] if x[0] == '"' else str(s.get(s.start(split(x), fr), split(x)['size'])) if split(x)['size'] in (1, 4) else '*' for x in parts)); continue
                m = re.match(r'go to (\d+)', l)
                if m: b = int(m[1]); break
                m = re.match(r'call "(\S+)" \((.*)\), then (\d+)', l)
                if m:
                    q = next(x for x in s.ps if x['name'] == m[1]); s.run(q, [s.start(split(x), fr) for x in re.findall(PL, m[2])]); s.depth -= 1; b = int(m[3]); break
                if l.startswith('call '): b = int(re.search(r'then (\d+)', l)[1]); break
                m = re.match(r'if (.*) go to (\d+), else (\d+)', l)
                if m:
                    yes = all(s.test(c, fr) for c in m[1].strip('()').split(' and ')) if ' and ' in m[1] else s.test(m[1], fr)
                    b = int(m[2] if yes else m[3]); break
                if l.startswith('leave'): return
                raise Exception('not modelled: ' + l)
            else: b += 1
    def test(s, c, fr):
        x, op, y = re.fullmatch(r'\(?(.*?) (=|<|<>) (.*?)\)?', c.strip()).groups()
        def v(e):
            if e == 'null': return 0
            if e.startswith('address of '): return s.start(split(e[11:]), fr) or 0
            return s.val(e, fr)
        return v(x) == v(y) if op == '=' else v(x) < v(y)
if __name__ == '__main__':
    for (d, f), lines in load(sys.argv[1]).items():
        if d == 'GC' or f == 'stb': continue
        for level in (True, False):
            if not level and MUT: continue
            m = M(programs(lines), d, level)
            src = open('/home/demo/Workspaces/koopa-rs-t1156/design/probes/shared-storage/' + f + '.cbl').read()
            m.indexes = set(re.findall(r'INDEXED BY (\w+)', src))
            for p in m.ps:
                for n, v in re.findall(r'(?:01|05) (\S+) PIC 9 VALUE (\d)', src):
                    for x in re.findall(re.escape(n) + r'#(\d+)\+1\b', ' '.join(sum(p['blocks'].values(), []))): m.mem[m.base[p['name']] + int(x)] = 48 + int(v)
            if f in ('svk', 'svq', 'svr'):   # the values of K1 and K2, whose groups alone are in the IR
                for n, v in (('R1', 1), ('R2', 2)): m.mem[m.base[f.upper()] + int(re.search(n + r'@(\d+)', ' '.join(lines))[1])] = 48 + v
            try: m.run(m.ps[0]); end = 'ends'
            except Stop as e: end = 'STOPS ' + str(e)
            except Exception as e: end = f'model: {type(e).__name__} {e}'
            print(f"{d} {f} {'default' if level else 'unguaranteed'}: {'/'.join(m.shown)} {end}{' warned ' + str(m.warned) if m.warned else ''} asked {m.asked}")
