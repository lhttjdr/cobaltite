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
open('p.toml','w').write('format = 1\n[[parameters]]\nname = "P"\nvalue = 123\n'); open('x.toml','w').write('format = 1\n[[parameters]]\nname = "P"\nvalue = "abc"\n')
for dia in ('MF','IBM'):
    three('par-p-'+dia,D%('01 p pic 9(3).'+red,'display "[" p "]"'),('--input','p.toml'),dia)
    three('par-q-'+dia,D%('01 p pic 9(3).'+red,'display "[" p "]"\ndisplay "[" q "]"'),('--input','p.toml'),dia)
    three('par-w-'+dia,D%('01 p pic 9(3).'+red,'move "ABCDEFGHIJ" to q\ndisplay "[" p "]"'),('--input','p.toml'),dia)
C='identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 g.\n 05 a pic 9(3) value 123.\n 05 b pic x(4) value "wxyz".\nprocedure division.\ncall "S" using a.\nstop run.\nend program M.\n'
for dia in ('MF','IBM'):
    three('call-p-'+dia,C+(D%('01 p pic 9(3).'+red,'display "[" p "]"')).replace('stop run','goback'),(),dia)
    three('call-q-'+dia,C+(D%('01 p pic 9(3).'+red,'display "[" p "]"\ndisplay "[" q(1:7) "]"\ndisplay "[" q "]"')).replace('stop run','goback'),(),dia)
