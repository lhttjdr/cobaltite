"""T1298 trials: programs, the rule of the design as a model over their text, and the executable of 2026-12-30 (before T1217)."""
import re, subprocess, os, json, shutil
B='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
W='/home/demo/tmp/T1298-d/w'
RULES='/home/demo/tmp/T1298-f/u.toml'
def prog(select, fd='', recs='01 r pic x(4).', body=None, head='', ws='', name='t', special='', tail='stop run.', f='f'):
    body = body or f'open output {f}\nmove "AA" to r write r\nmove "BB" to r write r after 1\nmove "CC" to r write r\nclose {f}\n'
    return (f'{head}\nidentification division.\nprogram-id. {name}.\nenvironment division.\n{special}input-output section.\nfile-control.\n'
            f'select {f} assign to {select}.\ndata division.\nfile section.\nfd {f} {fd}.\n{recs}\nworking-storage section.\n'
            f'01 w pic x(20) value "o.dat".\n01 n pic 9 value 2.\n01 r-after pic x(4) value "QQ".\n{ws}\nprocedure division.\n{body}\n{tail}\n')
def run(cmd, src, dialect='MF', args=(), name='p.cbl', rules=True, env=None):
    shutil.rmtree(W, ignore_errors=True); os.makedirs(W)
    open(f'{W}/{name}','w').write(src)
    a=[B,cmd,'--dialect',dialect]+(['--rules',RULES] if rules and dialect.startswith('MF') else [])+list(args)+['--format','free',name]
    p=subprocess.run(a,cwd=W,capture_output=True,timeout=170,stdin=subprocess.DEVNULL,env={**os.environ,**(env or {})})
    files={f:open(f'{W}/{f}','rb').read() for f in os.listdir(W) if f!=name and os.path.isfile(f'{W}/{f}')}
    err=[l for l in (p.stderr+p.stdout).decode('utf8','replace').splitlines() if 'only assumed' not in l]
    return p.returncode, files, err
