"""Runs the integration cases of B307. usage: ways.py <binary> <native lib> <out dir> [ids]; BIN=- runs only cobc (way B)."""
import json, os, re, shutil, subprocess, sys, glob
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
BIN, LIB, OUT = [os.path.abspath(a) for a in sys.argv[1:4]]
ONLY = set(sys.argv[4:])
CLANG = shutil.which('clang')
J = os.path.expanduser('~/jacoco/lib')
class E(dict): pass
def ok(out=None, err=(), no=(), files=None, absent=()): return dict(ok=True, out=out, err=err, no=no, files=files or {}, absent=absent)
def bad(err=(), out='', no=(), files=None, absent=(), code=None): return dict(ok=False, out=out, err=err if isinstance(err, (list, tuple)) else [err], no=no, files=files or {}, absent=absent, code=code)
CASES = []
def case(id, src, opts='--dialect MF', ways='rcJ', exp=None, env=None, toml=None, files=None, note='', fmt='FIXED', after=None, **over):
    """exp: for each way; over: r= c= J= K= L= G="""
    files = dict(files or {})
    srcs = src if isinstance(src, dict) else {'M.cbl': src}
    files.update(srcs)
    CASES.append(dict(id=id, srcs=list(srcs), files=files, opts=opts.split() + (['--format', fmt] if fmt else []), ways=ways, exp=exp, over=over, env=env or {}, toml=toml, note=note, fmt=fmt, after=after))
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
    elif w == 'F':
        o2 = [x for x in o if x not in ('--preprocess', '-I', '.')]
        cmd = [BIN, 'format', *o2, *s]; before = ''.join(open(os.path.join(d, x)).read() for x in s)
        code, out, err = sh(cmd, d, env); after = ''.join(open(os.path.join(d, x)).read() for x in s)
        if after == before: after = out
        out = 'TOKENS SAME' if before.split() == after.split() else 'TOKENS DIFFER ' + after
    return cmd, code, out, err, d
def one(c):
    res = []
    for w in c['ways']:
        cmd, code, out, err, d = way(c, w)
        x = c['over'].get(w, c['exp'] if w in 'rcJB' else None)
        why = []
        if 'panicked' in err or 'overflow' in err or (isinstance(code, int) and code < 0) or code in ('timeout', 101): why.append('crash or timeout')
        if x:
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
            if 'analyzed' in x and f"analyzed {json.dumps(x['analyzed'])}\n" not in out: why.append(f"analyzed other than {x['analyzed']}: {out[:200]}")
            if 'by' in x:  # which ways `check --for` tells as refused
                try: got = sorted({b for g in json.loads(out)['diagnostics'] for b in g.get('refused_by') or []})
                except Exception as e: got = repr(e)
                if got != sorted(x['by']): why.append(f"refused by {got}, expected {sorted(x['by'])}")
            if x['ok'] is not None and x['ok'] != (code == 0): why.append(f"exit {code}, expected {'0' if x['ok'] else 'not 0'}")
            if x.get('code') is not None and x['code'] != code: why.append(f"exit {code}, expected {x['code']}")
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
    import cases307  # noqa: it registers through case()
    todo = [c for c in CASES if not ONLY or re.match(r'\d+', c['id']).group() in ONLY or c['id'] in ONLY]
    with ThreadPoolExecutor(8) as p: all_ = [r for rs in p.map(one, todo) for r in rs]
    json.dump(all_, open(os.path.join(OUT, 'results.json'), 'w'), indent=1)
    for r in all_:
        mark = 'EQUAL' if r['judged'] and r['equal'] else 'DIFF ' if not r['equal'] else 'shown'
        print(f"{mark} {r['id']} {r['way']} exit={r['code']} out={r['out'][:160]!r}" if r['way'] in 'rcJB' else f"{mark} {r['id']} {r['way']} exit={r['code']}")
        if mark != 'EQUAL':
            for w in r['why']: print('      !', w[:400])
            if r['way'] in 'rcJB' or mark == 'DIFF ': print('      err:', r['err'][:700].replace('\n', '\n           '))
    print(f"TOTAL {len(all_)} runs, judged {sum(r['judged'] for r in all_)}, equal {sum(r['judged'] and r['equal'] for r in all_)}, different {sum(not r['equal'] for r in all_)}")
if __name__ == '__main__':
    sys.modules['ways'] = sys.modules['__main__']; os.makedirs(OUT, exist_ok=True); main()
