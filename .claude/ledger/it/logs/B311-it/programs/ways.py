"""Runs the integration cases of B311, by the runner of B310. usage: ways.py <binary> <native lib> <out dir> [ids]; <binary> = - runs only cobc (way B).
cases309.py and cases310.py: those of 309 and 310, which have to stay; cases311.py: the new ones (from 460 on).
WITH=T1402,T1390,T1228 or WITH=all: which of these three are in the tree (T1228 with T1207).
IT_RELEASE=MF:VC-9.0: each case with --dialect MF or MF:VC-2.3-U2, and no other, as that release: the same results, but for those which OTHER names with a page (case 460).
Ends with 1 for a difference, a way without an expected result, an id which is not there, another number of ways than NUMBER has for this WITH, or an
example of the guide which is not on its page or is not the same in en, zh and ja. To be started in the root of the worktree: the examples are read from docs/.
Exit codes (docs/using/status.md, json.md): 1 a refusal before the run, 3 a stop of the run. What a command tells is compared too: nothing where it
ends well, and else no line but those expected."""
import json, os, re, shutil, subprocess, sys, glob
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ONLY_COBC = sys.argv[1] == '-'
BIN, LIB, OUT = [os.path.abspath(a) for a in sys.argv[1:4]]
CERTAIN = {'T1268', 'T1150', 'T1277', 'T1316', 'T1265', 'T1278', 'T1279', 'T1334', 'T1323', 'T1309', 'T1135', 'T1385', 'T1331', 'T1369', 'T1306', 'T1391', 'T1339', 'T1285', 'T1282', 'T1232'}
TASKS = CERTAIN | {'T1402', 'T1390', 'T1228'}
RELEASE = os.environ.get('IT_RELEASE')
OTHER = {}  # id: why it is left out with IT_RELEASE: what the release has otherwise, with its page
HAS = set(filter(None, os.environ.get('WITH', '').split(','))) | CERTAIN
if 'all' in HAS: HAS = set(TASKS)
ONLY = set(sys.argv[4:])
CLANG = shutil.which('clang')
SOME = 'B' if ONLY_COBC else os.environ.get('IT_WAYS', 'rcJKkLGFIB')  # IT_WAYS: only some ways, for a try; it never ends with 0
J = os.path.expanduser('~/jacoco/lib')
# The ways of each number and group, written down here and not counted: a case or a way which is lost is seen by it. The key has the tasks which the cases need.
NEW310 = {(438, ''): 6, (440, ''): 3, (442, ''): 6, (444, ''): 3, (445, ''): 16, (445, 'T1306'): 1, (459, ''): 9, (446, ''): 6, (447, 'T1331'): 6, (449, 'T1306'): 2, (450, 'T1306 T1331'): 3, (451, 'T1306'): 2, (452, ''): 3, (453, 'T1369'): 6, (454, 'T1369'): 3}
NEW311 = {(461, 'T1402'): 6, (462, 'T1402 T1228'): 6, (463, 'T1402'): 1, (465, ''): 6, (465, 'T1228'): 12, (464, 'T1228'): 12, (466, ''): 9, (466, 'T1228'): 3, (474, 'T1402'): 6, (474, 'T1402 T1228'): 12, (475, 'T1402'): 6, (467, ''): 6, (468, ''): 9, (469, ''): 26, (470, 'T1390'): 26, (471, 'T1390'): 3, (472, 'T1390'): 2, (473, ''): 3, (476, ''): 6, (477, ''): 9, (478, ''): 9}
OF_RELEASE = {(387, ''): 9, (388, ''): 3, (389, ''): 10, (390, ''): 10, (391, ''): 1, (392, ''): 3, (393, ''): 6, (394, ''): 3, (396, ''): 4, (397, ''): 6, (398, ''): 9, (399, ''): 9, (400, ''): 7, (401, ''): 7, (402, 'T1268'): 1, (404, 'T1268'): 2, (405, 'T1150'): 10, (406, 'T1150'): 9, (407, 'T1277'): 12, (409, 'T1265'): 13, (410, 'T1278'): 7, (412, 'T1334'): 3, (413, 'T1334'): 9, (414, 'T1323'): 6, (415, 'T1323'): 4, (416, 'T1331'): 15, (417, 'T1150 T1331'): 6, (418, 'T1228'): 6, (419, 'T1228'): 6, (421, 'T1309'): 6, (422, 'T1309'): 7, (423, 'T1369'): 9, (424, 'T1369'): 3, (425, 'T1150 T1369'): 3, (430, 'T1316'): 10, (431, 'T1268 T1316'): 2, (432, 'T1277 T1316'): 8, (433, 'T1150 T1316'): 4, (434, 'T1316'): 3, (435, 'T1316'): 3, (436, 'T1316'): 3, (438, ''): 6, (440, ''): 3, (442, ''): 3, (444, ''): 3, (445, ''): 6, (445, 'T1306'): 1, (459, ''): 9, (446, ''): 6, (447, 'T1331'): 6, (449, 'T1306'): 2, (450, 'T1306 T1331'): 3, (451, 'T1306'): 2, (452, ''): 3, (453, 'T1369'): 6, (454, 'T1369'): 3, (467, ''): 6, (468, ''): 9, (469, ''): 9, (470, 'T1390'): 8, (471, 'T1390'): 3, (472, 'T1390'): 2, (473, ''): 3, (476, ''): 6, (477, ''): 9, (478, ''): 9}
NUMBER = {(387, ''): 16, (388, ''): 10, (389, ''): 14, (390, ''): 20, (391, ''): 2, (392, ''): 3, (393, ''): 9, (437, ''): 6, (394, ''): 3, (396, ''): 4, (397, ''): 36,
          (398, ''): 18, (399, ''): 16, (400, ''): 21, (401, ''): 7, (402, 'T1268'): 1, (403, 'T1268'): 1, (404, 'T1268'): 2, (405, 'T1150'): 10, (406, 'T1150'): 9,
          (407, 'T1277'): 24, (409, 'T1265'): 13, (410, 'T1278'): 7, (411, 'T1334'): 7, (412, 'T1334'): 16, (413, 'T1334'): 9, (414, 'T1323'): 20, (415, 'T1323'): 13,
          (416, 'T1331'): 15, (417, 'T1150 T1331'): 6, (418, 'T1228'): 18, (419, 'T1228'): 6, (421, 'T1309'): 6, (422, 'T1309'): 7, (423, 'T1369'): 9, (424, 'T1369'): 13, (425, 'T1150 T1369'): 3,
          (430, 'T1316'): 10, (431, 'T1268 T1316'): 2, (432, 'T1277 T1316'): 8, (433, 'T1150 T1316'): 4, (434, 'T1316'): 6, (435, 'T1316'): 6, (436, 'T1316'): 3,
          **NEW310, **NEW311}
if RELEASE: NUMBER = OF_RELEASE
FAULTS = []
assert HAS <= set(TASKS), HAS - set(TASKS)
PAGES = {}
def guide(page, text, n=0):
    """The n-th fenced block of docs/using/<page> which has this text, as it stands there; the same in en, zh and ja."""
    got = []
    for l in ('', 'zh/', 'ja/'):
        p = f'docs/{l}using/{page}'
        if p not in PAGES: PAGES[p] = re.findall(r'(?ms)^```[a-z]*\n(.*?)^```$', open(p, encoding='utf8').read()) if os.path.exists(p) else []
        b = [x for x in PAGES[p] if text in x]; got.append(b[n] if len(b) > n else None)
    if None in got: FAULTS.append([None, f'guide {page}: no block {n} with {text!r} in {[l for l, g in zip(("en", "zh", "ja"), got) if g is None]}'])
    elif len(set(got)) != 1: FAULTS.append([None, f'guide {page}: the block {n} with {text!r} is not the same in en, zh and ja'])
    return got[0] or 'NOT ON THE PAGE\n'
def ok(out=None, err=(), no=(), files=None, absent=()): return dict(ok=True, code=0, out=out, err=err, no=no, files=files or {}, absent=absent)
def bad(err=(), out='', no=(), files=None, absent=(), code=1): return dict(ok=False, out=out, err=err if isinstance(err, (list, tuple)) else [err], no=no, files=files or {}, absent=absent, code=code)
# T1279 (docs/using/status.md, "A run-time error of Micro Focus ends with 255"): an error of the program, by the words which are EXPECTED; what is not done or not known stays 3
RUN_TIME = ('error 163', 'there is no program', 'has no address', 'has to be from', 'goes up to byte', 'failed with the status', 'called again')
def status(c, x):
    text = ' '.join([x['err']] if isinstance(x['err'], str) else x['err'])
    if 'T1279' not in HAS or x.get('code') != 3 or 'MF' not in c['opts'][1] or 'not supported' in text or not any(t in text for t in RUN_TIME): return x.get('code')
    return 32 if any('windows' in o for o in c['opts']) else 255
def stop(*a, **k): return bad(*a, code=3, **k)  # the run began, and ends there
CASES = []
ASSUMED = 'What the program does may depend on rules which are only assumed: '
def case(id, src, opts='--dialect MF', ways='rcJ', exp=None, env=None, toml=None, files=None, note='', fmt='FIXED', after=None, proj=None, needs=None, assumed='', notes='', pre='', **over):
    """exp: for each way; over: r= c= J= K= L= G=. proj: a cobaltite.toml in place of opts. needs: the tasks without which the case is left out. pre: a shell line which is done in the folder before each way.
    assumed: the rules which the line about assumed rules has to name in each way which is not refused before the run (docs/using/rule-files.md, Rules which are only assumed).
    notes: what the translation to Java says of a number which a statement can cut: K+ the first digits of K, K- its sign, S! that S is always there, S? and S~ that a CALL and a CANCEL find no S, in the order of the source."""
    if needs and not set(needs.split()) <= HAS: return
    for f in FAULTS: f[0] = f[0] or re.match(r'\d+', id).group()  # a fault of a page is that of the case which is made of it: the next one
    if RELEASE:
        o = opts.split()
        if proj or o[0] != '--dialect' or o[1] not in ('MF', 'MF:VC-2.3-U2') or id in OTHER: return  # those of a site as downstream name 2.3 Update 2
        opts = ' '.join(['--dialect', RELEASE, *o[2:]])
    files = dict(files or {})
    srcs = src if isinstance(src, dict) else {'M.cbl': src}
    files.update(srcs)
    if proj: files['cobaltite.toml'] = proj; opts = '--project .'; fmt = ''
    CASES.append(dict(id=id, srcs=list(srcs), files=files, opts=opts.split() + (['--format', fmt] if fmt else []), ways=ways, exp=exp, over=over, env=env or {}, toml=toml, note=note, fmt=fmt, after=after, assumed=assumed, notes=notes.split(), pre=pre, needs=needs or ''))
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
    if c['pre']: subprocess.run(['bash', '-uc', c['pre']], cwd=d, stderr=subprocess.DEVNULL)  # mv -n ends with 1 or 0 where it keeps the file, by the version of coreutils; the files are judged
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
            first = re.search(r'program-id\.\s*"?([\w-]+)"?(?![\w"-]|\s+is\s+prototype)', (c['files'][s[0]].decode('latin1') if isinstance(c['files'][s[0]], bytes) else c['files'][s[0]]), re.I).group(1)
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
        open(d + '/cobaltite.toml', 'w').write(f'[project]\nname = "p"\nsources = ["src"]\n\n[copybooks]\npaths = ["."]\n\n[source]\nformat = "{c["fmt"].lower()}"\ndialect = "{dia.lower()}"\n{extra}')
        cmd = [BIN, 'analyze', '--compress', 'none', '--project', '.', '-o', 'out']; code, out, err = sh(cmd, d, env)
        g = d + '/out/graph.ndjson'; out = open(g).read() if os.path.exists(g) else 'NO GRAPH ' + out
    elif w == 'B':  # LIBCOB: the folder of libcob, where the program does not find it by itself
        std = c['env'].get('STD', 'default'); cobc = os.environ.get('COBALTITE_COBC') or shutil.which('cobc') or 'cobc'
        code, out, err = sh([cobc, '-x', *(['-free'] if c['fmt'] == 'FREE' else []), '-debug' if c['env'].get('DEBUG') else '-w', f'-std={std}', '-o', 'program', *s], d, {}); cmd = ['cobc', '-x', '-std=' + std, *s]
        if code == 0: a = err; code, out, err = sh(['./program'], d, {'LD_LIBRARY_PATH': ':'.join([os.environ.get('LD_LIBRARY_PATH', ''), os.path.dirname(os.path.dirname(cobc)) + '/lib', *re.findall(r'-L(\S+)', subprocess.run([cobc, '--info'], capture_output=True, text=True).stdout)])}); err = a + err
        else: err = '[cobc] ' + err
    elif w == 'I':  # a graph with --base after a change of the sources (`after`: file -> new text) equals the whole one
        shutil.copytree(d, d + '/p'); p = d + '/p'; os.makedirs(p + '/src')
        for s_ in s: shutil.move(os.path.join(p, s_), os.path.join(p, 'src', s_))
        dia = o[o.index('--dialect') + 1]
        open(p + '/cobaltite.toml', 'w').write(f'[project]\nname = "p"\nsources = ["src"]\n\n[copybooks]\npaths = ["."]\n\n[source]\nformat = "{c["fmt"].lower()}"\ndialect = "{dia.lower()}"\n')
        an = [BIN, 'analyze', '--compress', 'none', '--project', '.', '-o']
        code, out, err = sh(an + ['one'], p, env)
        if c['over'].get('I', {}).get('old_base'):  # the base says that it is of an older format
            m = p + '/one/manifest.json'; t = open(m).read(); new = re.sub(r'"format": *\d+', '"format": %d' % c['over']['I']['old_base'], t, count=1); open(m, 'w').write(new)
        for n, t in (c['after'] or {}).items(): open(os.path.join(p, 'src', n), 'w').write(t)
        c2 = sh(an + ['two', '--base', 'one/manifest.json'], p, env); c3 = sh(an + ['whole'], p, env); cmd = an + ['two', '--base', 'one/manifest.json']
        code = code or c2[0] or c3[0]; err += c2[2] + c3[2]
        if c['over'].get('I', {}).get('old_base'): return cmd, c2[0], c2[1] + ('GRAPH WRITTEN' if os.path.exists(p + '/two/upsert.jsonl') else ''), c2[2], d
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
    for w in [w for w in c['ways'] if w in SOME]:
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
            if x.get('once') and told.count(x['once']) != 1: why.append(f"told {told.count(x['once'])} times: {x['once']}")
            for text, want in (x.get('uses') or {}).items():  # the items which each statement with this text uses, as access:NAME; every one of them is judged by itself
                all_u = [v for v in map(json.loads, filter(None, out.split('\n')))]; ids = sorted(v['id'] for v in all_u if v.get('labels') == ['Statement'] and text in v['properties'].get('text', ''))
                if not ids: why.append(f'no statement with {text}')
                for n in ids:
                    got = sorted(v['properties'].get('access', '') + ':' + v['end']['id'].split('/')[-1].split(':')[-1] for v in all_u if v.get('label') == 'USES' and v['start']['id'] == n)
                    if got != sorted(want): why.append(f'uses of {text} in {n}: {got}, expected {sorted(want)}')
            for text, want in (x.get('copies') or {}).items():  # the statements with this text, each with the lines of the statements which copied it in, the outermost first
                got = [[int(p.rsplit(':', 2)[1]) for p in v['properties'].get('copy', [])] for v in map(json.loads, filter(None, out.split('\n'))) if v.get('labels') == ['Statement'] and text in v['properties'].get('text', '')]
                if sorted(got) != sorted(want): why.append(f'copy of {text}: lines {got}, expected {want}')
            for text, items in (x.get('not_uses') or {}).items():  # items which no statement with this text uses
                all_u = [v for v in map(json.loads, filter(None, out.split('\n')))]; ids = {v['id'] for v in all_u if v.get('labels') == ['Statement'] and text in v['properties'].get('text', '')}
                got = sorted({v['end']['id'].split('/')[-1].split(':')[-1] for v in all_u if v.get('label') == 'USES' and v['start']['id'] in ids} & set(items))
                if not ids or got: why.append(f'uses of {text}: has {got}, {len(ids)} statements')
            if 'books' in x:  # each edge COPIES: the form, the line of the statement and the book
                got = sorted([v['properties'].get('form'), v['properties'].get('line'), v['end']['id'].split(':', 1)[1]] for v in map(json.loads, filter(None, out.split('\n'))) if v.get('label') == 'COPIES')
                if got != sorted(x['books']): why.append(f"COPIES {got}, expected {sorted(x['books'])}")
            if 'copied' in x:  # the same for the one error of `check --json`
                try: got = [[g['line'] for g in d['position']['copy']] for d in json.loads(out)['diagnostics'] if d.get('severity') == 'error']
                except Exception as e: got = repr(e)
                if got != [x['copied']]: why.append(f"copy of the errors: lines {got}, expected {[x['copied']]}")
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
            if w not in 'rcJB': wanted = ['1 files, 1 changed, 0 not formatted'] if w == 'F' else wanted if x.get('old_base') else x.get('warns', [])  # these tell on the standard output
            if w in 'rcJ' and x['code'] != 1:
                want = [ASSUMED + c['assumed']] if c['assumed'] else []; got = [l for l in lines if l.startswith(ASSUMED)]
                if got != want: why.append(f'assumed rules {got}, expected {want}')
                lines = [l for l in lines if not l.startswith(ASSUMED)]
                want = [{'+': f'note: {n[:-1]} can lose the first digits of a large number here', '-': f'note: {n[:-1]} has no sign, so a negative number loses it here', '!': f'note: what to do if {n[:-1]} cannot be called is left out, as it is always there', '?': f'note: CALL of {n[:-1]}, which is not among the given programs, does what cobaltite run does without a description of the input which tells of it', '~': f'note: CANCEL of {n[:-1]} is left out, as it is not among the given programs'}[n[-1]] for n in c['notes']] if w == 'J' else []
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
    import cases309, cases310, cases311  # noqa: they register through case()
    todo = [c for c in CASES if not ONLY or re.match(r'\d+', c['id']).group() in ONLY or c['id'] in ONLY]
    faults = [f'{i}: no such case in a tree with {sorted(HAS)}' for i in sorted(ONLY) if not any(i in (c['id'], re.match(r'\d+', c['id']).group()) for c in CASES)]
    asked = {re.match(r'\d+', c['id']).group() for c in todo}; faults += [t for n, t in FAULTS if n is None or n in asked or not todo]
    if not ONLY_COBC:
        there = {}
        for c in todo: k = (int(re.match(r'\d+', c['id']).group()), c['needs']); there[k] = there.get(k, 0) + len(c['ways'])
        want = {k: v for k, v in NUMBER.items() if set(k[1].split()) <= HAS and (not ONLY or str(k[0]) in ONLY)}
        for k in sorted(want.keys() | (there.keys() if not any(not i.isdigit() for i in ONLY) else set())):
            if there.get(k, 0) != want.get(k, 0): faults.append(f"{k[0]}{' with ' + k[1] if k[1] else ''}: {there.get(k, 0)} ways, expected {want.get(k, 0)}")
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
    if 'IT_WAYS' in os.environ: faults.append('IT_WAYS is set: not all ways were asked')
    for f in faults: print('FAULT', f)
    return 1 if faults or not all(r['judged'] and r['equal'] for r in all_) else 0
if __name__ == '__main__':
    sys.modules['ways'] = sys.modules['__main__']; os.makedirs(OUT, exist_ok=True); sys.exit(main())
