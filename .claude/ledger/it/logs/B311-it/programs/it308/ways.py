"""Runs the integration cases of B308. usage: ways.py <binary> <native lib> <out dir> [ids]; <binary> = - runs only cobc (way B).
WITH=T1135,T1125 (both by default): which of the two tasks that can be left out are in the tree; WITH= for none of them.
Ends with 1 for a difference, a way without an expected result, an id which is not there, or another number of ways than NUMBER has for this WITH.
Exit codes (docs/using/status.md, json.md): 1 a refusal before the run, 3 a stop of the run. What a command tells is compared too: nothing where it
ends well, and else no line but those expected."""
import json, os, re, shutil, subprocess, sys, glob
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ONLY_COBC = sys.argv[1] == '-'
BIN, LIB, OUT = [os.path.abspath(a) for a in sys.argv[1:4]]
HAS = set(filter(None, os.environ.get('WITH', 'T1135,T1125').split(',')))
ONLY = set(sys.argv[4:])
CLANG = shutil.which('clang')
J = os.path.expanduser('~/jacoco/lib')
# The ways of each number, written down here and not counted: a case or a way which is lost is seen by it. NEEDS: the numbers which are there only with a task.
NUMBER = {343: 16, 344: 8, 345: 10, 346: 5, 347: 3, 348: 6, 349: 8, 350: 19, 351: 5, 352: 9, 353: 8, 354: 13, 355: 8, 356: 6, 357: 12, 
          358: 17, 359: 3, 360: 6, 361: 12, 362: 3, 363: 3, 364: 4, 365: 8, 366: 3, 367: 4, 368: 5, 369: 4, 380: 6, 381: 6, 382: 6, 
          383: 6, 384: 6, 385: 4, 386: 3}
NEEDS = {380: 'T1125', 381: 'T1125', 382: 'T1125', 383: 'T1125', 384: 'T1125', 385: 'T1135', 386: 'T1135'}
assert HAS <= {'T1135', 'T1125'}, HAS
RELEASE = os.environ.get('IT_RELEASE')
if RELEASE:  # as above, of the cases which are asked as another release
    NUMBER = {343: 16, 344: 8, 345: 10, 346: 5, 347: 3, 348: 6, 350: 4, 352: 9, 353: 8, 354: 4, 355: 4, 356: 6, 357: 4, 358: 17, 359: 3, 360: 6, 361: 12, 362: 3, 363: 3, 364: 4, 365: 8, 366: 3, 367: 4, 368: 5, 380: 6, 381: 6, 382: 6, 384: 6, 385: 4, 386: 3}
    NEEDS = {k: v for k, v in NEEDS.items() if k in NUMBER}
def ok(out=None, err=(), no=(), files=None, absent=()): return dict(ok=True, code=0, out=out, err=err, no=no, files=files or {}, absent=absent)
def bad(err=(), out='', no=(), files=None, absent=(), code=1): return dict(ok=False, out=out, err=err if isinstance(err, (list, tuple)) else [err], no=no, files=files or {}, absent=absent, code=code)
# T1279 of delivery 310 (docs/using/status.md): the table of it310/ways.py. An error of the program in Micro Focus ends with 255, with the rules of Windows 32; what is not done or not known stays 3
RUN_TIME = ('error 163', 'there is no program', 'has no address', 'has to be from', 'goes up to byte', 'failed with the status', 'called again')
def status(c, x):
    text = ' '.join([x['err']] if isinstance(x['err'], str) else x['err'])
    if x.get('code') != 3 or 'MF' not in c['opts'][1] or 'not supported' in text or not any(t in text for t in RUN_TIME): return x.get('code')
    return 32 if any('windows' in o for o in c['opts']) else 255
def stop(*a, **k): return bad(*a, code=3, **k)  # the run began, and ends there
CASES = []
ASSUMED = 'What the program does may depend on rules which are only assumed: '
def case(id, src, opts='--dialect MF', ways='rcJ', exp=None, env=None, toml=None, files=None, note='', fmt='FIXED', after=None, proj=None, needs=None, assumed='', notes='', **over):
    """exp: for each way; over: r= c= J= K= L= G=. proj: a cobaltite.toml in place of opts. needs: the task without which the case is left out.
    assumed: the rules which the line about assumed rules has to name in each way which is not refused before the run (docs/using/rule-files.md, Rules which are only assumed).
    notes: what the translation to Java says of a number which a statement can cut: K+ the first digits of K, K- its sign, in the order of the source."""
    if needs and needs not in HAS: return
    if RELEASE:  # case 460 of B311: each case with --dialect MF or MF:VC-2.3-U2 as another release: the same results
        o = opts.split()
        if proj or o[0] != '--dialect' or o[1] not in ('MF', 'MF:VC-2.3-U2'): return
        opts = ' '.join(['--dialect', RELEASE, *o[2:]])
    files = dict(files or {})
    srcs = src if isinstance(src, dict) else {'M.cbl': src}
    files.update(srcs)
    if proj: files['cobaltite.toml'] = proj; opts = '--project .'; fmt = ''
    CASES.append(dict(id=id, srcs=list(srcs), files=files, opts=opts.split() + (['--format', fmt] if fmt else []), ways=ways, exp=exp, over=over, env=env or {}, toml=toml, note=note, fmt=fmt, after=after, assumed=assumed, notes=notes.split()))
def sh(cmd, cwd, env):
    e = dict(os.environ); e.update(env)
    try:
        p = subprocess.run(cmd, cwd=cwd, env=e, stdin=subprocess.DEVNULL, capture_output=True, timeout=180)
        return p.returncode, p.stdout.decode('utf8', 'replace').replace('\r', ''), p.stderr.decode('utf8', 'replace')
    except subprocess.TimeoutExpired:
        return 'timeout', '', 'TIMEOUT'
def way(c, w):
    d = os.path.join(OUT, re.sub(r'[^\w.-]', '_', c['id']), w); shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    for n, t in c['files'].items():
        p = os.path.join(d, n); os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, 'wb').write(t if isinstance(t, bytes) else t.encode())
    env = dict(c['env'])
    if c['toml'] is not None: open(os.path.join(d, 'in.toml'), 'w').write(c['toml'])
    o, s = c['opts'], c['srcs']
    inp = ['--input', 'in.toml'] if c['toml'] is not None else []
    if w == 'r': cmd = [BIN, 'run', *o, *inp, *s]; code, out, err = sh(cmd, d, env)
    elif w == 'c':
        cmd = [BIN, 'compile', *o, '--clang', CLANG, '--native-lib', LIB, '--optimize', '0', '-o', 'program', *s]
        code, out, err = sh(cmd, d, env)
        if code == 0:
            if inp: env['COBALTITE_INPUT'] = 'in.toml'
            a = err; code, out, err = sh(['./program'], d, env); err = a + err
        else: err = '[compile] ' + err
    elif w == 'J':
        cmd = [BIN, 'java', '--classes', *o, '-o', 'j', *s]; code, out, err = sh(cmd, d, env)
        if code == 0:
            first = re.search(r'program-id\.\s*"?([\w-]+)', (c['files'][s[0]].decode('latin1') if isinstance(c['files'][s[0]], bytes) else c['files'][s[0]]), re.I).group(1)
            cls = [os.path.basename(f)[:-6] for f in glob.glob(d + '/j/*.class')]
            main = next((k for k in cls if k.lower() == first.replace('-', '_').lower() or k.lower() == first.replace('-', '').lower()), first)
            if inp: env['COBALTITE_INPUT'] = 'in.toml'
            a = err; code, out, err = sh(['java', '-XX:TieredStopAtLevel=1', '-XX:+UseSerialGC', '-XX:-UsePerfData', '-cp', 'j', main], d, env); err = a + err
        else: err = '[java] ' + err
    elif w == 'K': cmd = [BIN, 'check', '--json', '--for', 'run,compile,java', *o, *s]; code, out, err = sh(cmd, d, env)
    elif w == 'k': cmd = [BIN, 'check', *o, *s]; code, out, err = sh(cmd, d, env)
    elif w == 'L': cmd = [BIN, 'lint', *[x for x in o if not x.startswith('U') or '=' not in x if x != '--unspecified'], *s]; code, out, err = sh(cmd, d, env)
    elif w == 'G':
        os.makedirs(d + '/src')
        for s_ in s: shutil.move(os.path.join(d, s_), os.path.join(d, 'src', s_))
        dia = o[o.index('--dialect') + 1]
        extra = f'rules = ["{o[o.index("--rules") + 1]}"]\n' if '--rules' in o else ''
        open(d + '/cobaltite.toml', 'w').write(f'[project]\nname = "p"\nsources = ["src"]\n\n[source]\nformat = "{c["fmt"].lower()}"\ndialect = "{dia.lower()}"\n{extra}')
        cmd = [BIN, 'analyze', '--compress', 'none', '--project', '.', '-o', 'out']; code, out, err = sh(cmd, d, env)
        g = d + '/out/graph.ndjson'; out = open(g).read() if os.path.exists(g) else 'NO GRAPH ' + out
    elif w == 'B':
        std = c['env'].get('STD', 'default'); cobc = os.environ.get('COBALTITE_COBC') or shutil.which('cobc') or 'cobc'
        code, out, err = sh([cobc, '-x', '-debug' if c['env'].get('DEBUG') else '-w', f'-std={std}', '-o', 'program', *s], d, {}); cmd = ['cobc', '-x', '-std=' + std, *s]
        if code == 0: a = err; code, out, err = sh(['./program'], d, {'LD_LIBRARY_PATH': ':'.join([os.environ.get('LD_LIBRARY_PATH', ''), *glob.glob(os.path.dirname(os.path.dirname(cobc)) + '/lib/**/', recursive=True)])}); err = a + err
        else: err = '[cobc] ' + err
    elif w == 'I':  # a graph with --base after a change of the sources (`after`: file -> new text) equals the whole one
        shutil.copytree(d, d + '/p'); p = d + '/p'; os.makedirs(p + '/src')
        for s_ in s: shutil.move(os.path.join(p, s_), os.path.join(p, 'src', s_))
        dia = o[o.index('--dialect') + 1]
        open(p + '/cobaltite.toml', 'w').write(f'[project]\nname = "p"\nsources = ["src"]\n\n[source]\nformat = "{c["fmt"].lower()}"\ndialect = "{dia.lower()}"\n')
        an = [BIN, 'analyze', '--compress', 'none', '--project', '.', '-o']
        code, out, err = sh(an + ['one'], p, env)
        for n, t in (c['after'] or {}).items(): open(os.path.join(p, 'src', n), 'w').write(t)
        c2 = sh(an + ['two', '--base', 'one/manifest.json'], p, env); c3 = sh(an + ['whole'], p, env); cmd = an + ['two', '--base', 'one/manifest.json']
        code = code or c2[0] or c3[0]; err += c2[2] + c3[2]
        def lines(f): return [json.loads(l) for l in open(f'{p}/{f}') if l.strip()]
        key = lambda v: v['id'] if v.get('type') == 'node' else json.dumps({k: x for k, x in v.items() if k != 'id'}, sort_keys=True)  # the ids of edges are numbers of the run
        try:
            g = {key(v): v for v in lines('one/graph.ndjson')}
            for x in lines('two/delete.jsonl'):
                if 'unit' in x:
                    gone = {k for k, v in g.items() if v.get('type') == 'node' and v.get('properties', {}).get('unit') == x['unit']}
                    g = {k: v for k, v in g.items() if k not in gone and v.get('start', {}).get('id') not in gone and v.get('end', {}).get('id') not in gone}
                else: g.pop(x['id'], None)
            for v in lines('two/upsert.jsonl'): g[key(v)] = v
            for t in (g,): [v.pop('id', None) for v in t.values() if v.get('type') != 'node']
            whole = {key(v): v for v in lines('whole/graph.ndjson')}; [v.pop('id', None) for v in whole.values() if v.get('type') != 'node']
            bad_ = [k for k in g.keys() | whole.keys() if g.get(k) != whole.get(k)]
            edges = sorted(v['start']['id'] + ' > ' + v['end']['id'] for v in whole.values() if v.get('label') == 'CALLS')
            out = f"{'SAME AS WHOLE' if not bad_ else 'OTHER THAN WHOLE'} {len(whole)} {sorted(bad_)[:5]} analyzed {json.dumps(json.load(open(p + '/two/manifest.json')).get('analyzed'))}\nCALLS {json.dumps([e.replace('statement:', '').replace('program:', '') for e in edges])}"
        except Exception as x: err += 'NO COMPARISON ' + repr(x)
    elif w == 'F':  # the text of `before` is formatted: exactly the text of `text` comes out, a second time changes nothing, and it runs as way r
        x = c['over']['F']; name = os.path.join(d, 'M.cbl'); open(name, 'w').write(x['before'])
        o2 = [x_ for x_ in o if x_ not in ('--preprocess', '-I', '.')]
        cmd = [BIN, 'format', *o2, 'M.cbl']; code, out, err = sh(cmd, d, env); got = open(name).read()
        again = sh([BIN, 'format', '--check', *o2, 'M.cbl'], d, env)
        ran = sh([BIN, 'run', *o, 'M.cbl'], d, env); line = ASSUMED + c['assumed'] + '\n' if c['assumed'] else ''
        out = ('' if got == x['text'] else f'OTHER TEXT {got!r}') + ('' if again[0] == 0 else f'NOT THE SAME TWICE {again}') + ('' if (ran[0], ran[1], ran[2]) == (0, c['exp']['out'], line) else f'RUNS OTHERWISE {ran}')
    return cmd, code, out, err, d
def one(c):
    res = []
    for w in (c['ways'] if not ONLY_COBC else [w for w in c['ways'] if w == 'B']):
        cmd, code, out, err, d = way(c, w)
        x = c['over'].get(w, c['exp'] if w in 'rcJB' else None)
        why = []
        if 'panicked' in err or 'overflow' in err or (isinstance(code, int) and code < 0) or code in ('timeout', 101): why.append('crash or timeout')
        if x:
            x = dict(x, code=status(c, x) if w in 'rcJ' else x.get('code'))
            if w == 'G' and x['err']:  # the graph: its CALLS as `from > to`
                told = '\n'.join(v['start']['id'] + ' > ' + v['end']['id'] for v in map(json.loads, filter(None, out.split('\n'))) if v.get('label') == 'CALLS')
            elif w in 'KkLGFI': told = out + err
            else: told = err
            if w in 'GI' and 'calls' in x:  # every edge CALLS of the graph, no more and no fewer
                try: got = sorted(json.loads(out.split('\nCALLS ')[1])) if w == 'I' else sorted(v['start']['id'].replace('statement:', '') + ' > ' + v['end']['id'].replace('program:', '') for v in map(json.loads, filter(None, out.split('\n'))) if v.get('label') == 'CALLS')
                except Exception as e: got = repr(e)
                if got != sorted(x['calls']): why.append(f"CALLS {got}, expected {sorted(x['calls'])}")
                if code != 0: why.append(f'exit {code} of analyze')
            for t, n in (x.get('statements') or {}).items():
                got = sum(v.get('labels') == ['Statement'] and t in v['properties'].get('text', '') for v in map(json.loads, filter(None, out.split('\n'))))
                if got != n: why.append(f'{got} statements with {t}, expected {n}')
            if 'fil003' in x:  # the lines with FIL003, no more and no fewer
                got = sorted({(m[1], int(m[2])) for m in re.finditer(r'(?m)^(?:\S*/)?([\w.-]+?):(\d+):\d+: .*\[FIL003\]', out + err)})
                if got != sorted(x['fil003']): why.append(f"FIL003 at {got}, expected {sorted(x['fil003'])}")
            if 'reach' in x or 'unknown' in x:  # which statements give what a statement reads, and what the graph says that it does not know of it
                all_n = [v for v in map(json.loads, filter(None, out.split('\n')))]
                sid = lambda v, e: v[e]['id'].replace('statement:', '')
                gives = {}
                for v in all_n:
                    if v.get('label') == 'DEFINES_INTO': gives.setdefault(v['end']['id'], set()).add(sid(v, 'start'))
                for read, want in x.get('reach', {}).items():
                    got = sorted({w for v in all_n if v.get('label') == 'REACHES' and sid(v, 'end') == read for w in gives.get(v['start']['id'], ())})
                    if got != sorted(want): why.append(f'{read} reads what {got} give, expected {want}')
                for text, want in x.get('unknown', {}).items():
                    got = [v['properties'].get('unknown') for v in all_n if v.get('labels') == ['Statement'] and text in v['properties'].get('text', '')]
                    if not got or any(sorted(g or []) != sorted(want) for g in got): why.append(f'unknown of {text}: {got}, expected {want}')
            if 'analyzed' in x and f"analyzed {json.dumps(x['analyzed'])}\n" not in out: why.append(f"analyzed other than {x['analyzed']}: {out[:200]}")
            if 'by' in x:  # which ways `check --for` tells as refused
                try: got = sorted({b for g in json.loads(out)['diagnostics'] for b in g.get('refused_by') or []})
                except Exception as e: got = repr(e)
                if got != sorted(x['by']): why.append(f"refused by {got}, expected {sorted(x['by'])}")
            if w == 'F' and out: why.append(out[:1500])
            lines = [l for l in err.replace('[compile] ', '').replace('[java] ', '').split('\n') if l.strip()]
            wanted = [x['err']] if isinstance(x['err'], str) else list(x['err'])
            if w not in 'rcJB': wanted = ['1 files, 1 changed, 0 not formatted'] if w == 'F' else []  # these tell on the standard output
            if w in 'rcJ' and x['code'] != 1:
                want = [ASSUMED + c['assumed']] if c['assumed'] else []; got = [l for l in lines if l.startswith(ASSUMED)]
                if got != want: why.append(f'assumed rules {got}, expected {want}')
                lines = [l for l in lines if not l.startswith(ASSUMED)]
                want = [{'+': f'note: {n[:-1]} can lose the first digits of a large number here', '-': f'note: {n[:-1]} has no sign, so a negative number loses it here'}[n[-1]] for n in c['notes']] if w == 'J' else []
                got = [l.split(': ', 1)[1] for l in lines if ': note: ' in l]
                if got != want: why.append(f'notes {got}, expected {want}')
                lines = [l for l in lines if ': note: ' not in l]
            for l in lines:
                if not any(e in l for e in wanted): why.append(f'told besides on the standard error: {l}')
            if w == 'K':  # no error but the one which is expected
                try: more = [g for g in json.loads(out)['diagnostics'] if g.get('severity') == 'error' and not any(e in g['text'] for e in ([x['err']] if isinstance(x['err'], str) else x['err']))]
                except Exception as e: more = repr(e)
                if more: why.append(f'told besides: {json.dumps(more)[:300]}')
            if x.get('code') is None: why.append('the case has no expected exit code')
            elif x['code'] != code: why.append(f"exit {code}, expected {x['code']}")
            if x['out'] is not None and w in 'rcJB' and x['out'] != out: why.append(f"output {out!r}, expected {x['out']!r}")
            for t in ([x['err']] if isinstance(x['err'], str) else x['err']):
                if t not in told.replace('\\"', '"'): why.append(f'not told: {t}')
            for t in ([x['no']] if isinstance(x['no'], str) else x['no']):
                if t in told: why.append(f'told, but should not be: {t}')
            for n, t in x['files'].items():
                p = os.path.join(d, n); got = open(p, 'rb').read().decode('latin1') if os.path.exists(p) else None
                if got is None or got != t: why.append(f'file {n}: {got!r}, expected {t!r}')
            for n in x['absent']:
                if os.path.exists(os.path.join(d, n)): why.append(f'file {n} was made')
        res.append(dict(id=c['id'], way=w, cmd=' '.join(cmd).replace(BIN, 'cobaltite').replace(LIB, '<lib>'), env=c['env'], code=code, out=out, err=err, judged=bool(x), equal=not why, why=why, note=c['note']))
    return res
def main():
    import cases308  # noqa: it registers through case()
    todo = [c for c in CASES if not ONLY or re.match(r'\d+', c['id']).group() in ONLY or c['id'] in ONLY]
    faults = [f'{i}: no such case in a tree with {sorted(HAS)}' for i in sorted(ONLY) if not any(i in (c['id'], re.match(r'\d+', c['id']).group()) for c in CASES)]
    if not ONLY_COBC:
        there = {}
        for c in todo: n = int(re.match(r'\d+', c['id']).group()); there[n] = there.get(n, 0) + len(c['ways'])
        for n in {n for n in NUMBER if NEEDS.get(n, '') in HAS | {''}} | set(there) if not ONLY else {int(i) for i in ONLY if i.isdigit()} & set(NUMBER):
            if there.get(n, 0) != NUMBER.get(n, 0): faults.append(f'{n}: {there.get(n, 0)} ways, expected {NUMBER.get(n, 0)}')
    with ThreadPoolExecutor(8) as p: all_ = [r for rs in p.map(one, todo) for r in rs]
    json.dump(all_, open(os.path.join(OUT, 'results.json'), 'w'), indent=1)
    for r in all_:
        mark = 'EQUAL' if r['judged'] and r['equal'] else 'DIFF ' if not r['equal'] else 'shown'
        print(f"{mark} {r['id']} {r['way']} exit={r['code']} out={r['out'][:160]!r}" if r['way'] in 'rcJB' else f"{mark} {r['id']} {r['way']} exit={r['code']}")
        if mark != 'EQUAL':
            for w in r['why']: print('      !', w[:400])
            if r['way'] in 'rcJB' or mark == 'DIFF ': print('      err:', r['err'][:700].replace('\n', '\n           '))
    print(f"TOTAL {len(all_)} runs, judged {sum(r['judged'] for r in all_)}, equal {sum(r['judged'] and r['equal'] for r in all_)}, different {sum(not r['equal'] for r in all_)}")
    if not all_: faults.append('nothing ran')
    for f in faults: print('FAULT', f)
    return 1 if faults or not all(r['judged'] and r['equal'] for r in all_) else 0
if __name__ == '__main__':
    sys.modules['ways'] = sys.modules['__main__']; os.makedirs(OUT, exist_ok=True); sys.exit(main())
