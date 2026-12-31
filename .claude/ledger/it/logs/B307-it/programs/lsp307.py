"""Case 333: the editor with both files of 314-short open. usage: lsp307.py <cobaltite-lsp> <out>"""
import json, os, pathlib, queue, shutil, subprocess, sys, threading
LSP, OUT = [os.path.abspath(a) for a in sys.argv[1:3]]
sys.argv = ['ways.py', LSP, LSP, OUT]
import ways; sys.modules['ways'] = ways
import cases307
d = OUT + '/lsp'; shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
get = lambda i: next(c for c in ways.CASES if c['id'] == i)['files']
with_, without = get('314-short')['M.cbl'], get('314-short-plain')['M.cbl']
files = {'M.cbl': with_, 'ORDERS.cbl': get('314-short')['ORDERS.cbl'], 'cobaltite.toml': '[source]\ndialect = "mf"\nformat = "fixed"\n'}
for n, t in files.items(): open(f'{d}/{n}', 'w').write(t)
uri = lambda n: pathlib.Path(d, n).as_uri()
p = subprocess.Popen([LSP], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
got = queue.Queue()
def read():
    while True:
        n = 0
        while (l := p.stdout.readline().strip()):
            if l.lower().startswith(b'content-length:'): n = int(l.split(b':')[1])
        if not n: return
        got.put(json.loads(p.stdout.read(n)))
threading.Thread(target=read, daemon=True).start()
def send(method, params, id=None):
    b = json.dumps({'jsonrpc': '2.0', 'method': method, 'params': params, **({'id': id} if id else {})}).encode()
    p.stdin.write(b'Content-Length: %d\r\n\r\n' % len(b) + b); p.stdin.flush()
def told(version):  # what is told of M.cbl for this version, the last of it within 3 seconds of silence
    r = None
    while True:
        try: m = got.get(timeout=60 if r is None else 3)
        except queue.Empty: return r
        if m.get('method') == 'textDocument/publishDiagnostics' and m['params']['uri'] == uri('M.cbl') and m['params'].get('version') == version:
            r = sorted((x['message'], x['range']['start']['line'] + 1) for x in m['params']['diagnostics'])
send('initialize', {'processId': None, 'rootUri': None, 'capabilities': {}, 'workspaceFolders': [{'uri': uri(''), 'name': 'it'}]}, 1)
while got.get(timeout=60).get('id') != 1: pass
send('initialized', {})
def open_(n, t): send('textDocument/didOpen', {'textDocument': {'uri': uri(n), 'languageId': 'cobol', 'version': 1, 'text': t}})
def change(v, t): send('textDocument/didChange', {'textDocument': {'uri': uri('M.cbl'), 'version': v}, 'contentChanges': [{'text': t}]})
open_('ORDERS.cbl', files['ORDERS.cbl']); open_('M.cbl', with_)
one = told(1); change(2, without); two = told(2); change(3, with_); three = told(3)
send('shutdown', None, 2); send('exit', None)
is_told = lambda r: any(cases307.SH in m for m, _ in r or [])
ok = is_told(one) and two is not None and not is_told(two) and three == one
print(f"LSP 333: {'EQUAL' if ok else 'DIFF'} with the clause {one}; without {two}; again {three}")
p.kill()
