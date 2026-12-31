import sys,subprocess,os,tempfile,shutil; sys.argv=[sys.argv[0]]+sys.argv[1:]
src=open(os.path.dirname(os.path.abspath(__file__))+'/runcases.py').read(); ns={}
exec(src[src.index('def unesc'):src.index('bad=n=0')],ns); unesc=ns['unesc']
T='/home/demo/Workspaces/koopa-rs-t1334/apps/cobaltite-cli/tests/file_cases.txt'; n=bad=0
for case in open(T).read().split('=== ')[1:]:
    title,rest=case.split('\n',1)
    if not any(title.lower().startswith(i) for i in sys.argv[1].lower().split(',')) or ' dialect GC ' not in rest.split('\n')[0]+' ': continue
    facts,rest=rest.split('\n',1); b,rest=rest.split('--- source\n',1); s,after=rest.split('--- out\n',1)
    out='\n'.join(l for l in after.split('\n') if not l.startswith('--- ')).strip('\n'); d=tempfile.mkdtemp(dir=os.path.dirname(os.path.abspath(__file__)))
    for l in b.split('\n'):
        if l.startswith('--- in '): nm,_,t=l[7:].partition(' '); open(d+'/'+nm,'wb').write(unesc(t))
    open(d+'/m.cbl','w').write(s); c=subprocess.run(['cobc','-x','-free','m.cbl','-o','p'],cwd=d,capture_output=True,text=True); n+=1
    if c.returncode: bad+=1; print('##',title[:80],'cobc:',c.stderr[:300]); shutil.rmtree(d); continue
    env=dict(os.environ,LD_LIBRARY_PATH='/home/demo/.local/share/mise/nix/Ww/r/AAAAM-gnucobol-3.2-lib/lib',); o=subprocess.run(['./p'],cwd=d,env=env,capture_output=True,stdin=subprocess.DEVNULL)
    so=o.stdout.decode('latin1').strip('\n'); why=[]
    if so!=out: why.append('out:\n'+so.encode('unicode_escape').decode().replace('\\n','\n'))
    for l in after.split('\n'):
        if l.startswith('--- file '):
            nm,_,t=l[9:].partition(' '); got=open(d+'/'+nm,'rb').read() if os.path.exists(d+'/'+nm) else None
            if got!=unesc(t): why.append(f'file {nm}: {got}')
    if why: bad+=1; print('##',title[:90],o.returncode,'\n',*why,'\n',o.stderr.decode()[:200])
    shutil.rmtree(d)
print(n,'cases,',bad,'differ from cobc')
