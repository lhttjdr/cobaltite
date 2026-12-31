import subprocess,sys,os
from probe import *
D='identification division.\nprogram-id. S.\ndata division.\nlinkage section.\n%s\nprocedure division using p.\n%s\nstop run.\nend program S.\n'
def three(n,src,extra=(),dia='MF'):
    open(n+'.cbl','w').write(src); o=[]
    base=['--dialect',dia,'--format','FREE']
    r=subprocess.run(['nice',B,'run',*base,*extra,n+'.cbl'],capture_output=True); o.append(('run',r))
    m=subprocess.run(['nice',B,'compile',*base,n+'.cbl','-o',n+'.x'],capture_output=True)
    env=dict(os.environ); 
    if extra: env['COBALTITE_INPUT']=extra[1]
    o.append(('compiled',subprocess.run(['./'+n+'.x'],capture_output=True,env=env) if m.returncode==0 else m))
    d='j_'+n; j=subprocess.run(['nice',B,'java',*base,'-o',d,n+'.cbl'],capture_output=True)
    if j.returncode==0:
        c=subprocess.run(f'cd {d} && javac -nowarn *.java',shell=True,capture_output=True); 
        cls='M' if 'program-id. M' in src else 'S'
        o.append(('java',subprocess.run(['java','-cp',d,cls],capture_output=True,env=env) if c.returncode==0 else c))
    else: o.append(('java',j))
    subprocess.run(['rm','-rf',d,n+'.x'])
    for w,r in o:
        e=[l for l in r.stderr.decode('latin1').split('\n') if l and not l.startswith(('What','note','thread')) and 'warning' not in l]
        print(n,'|',w,'|',r.returncode,repr(r.stdout.decode('latin1')),(e[0][:260] if e else ''),flush=True)
red='\n01 q redefines p pic x(10).'
