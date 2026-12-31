import re,subprocess,os,sys
B='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
W='/home/demo/Workspaces/koopa-rs-t1213-debugging/'
t=open(W+'apps/cobaltite-cli/tests/debugging_lines_cases.txt').read()
rows={l.split('\t')[0]:l.split('\t') for l in open(W+'design/cases/debugging-lines.tsv').read().split('\n')[1:] if l}
os.makedirs('rm5',exist_ok=True)
for c in t.split('\n=== ')[1:]:
    i=c.split()[0]; parts=c.split('\n--- '); g=dict((p.split('\n',1)+[''])[:2] for p in parts[1:])
    if ' RM' not in next(k for k in g if k.startswith('dialects')): continue
    d=f'rm5/{i[4:]}'; os.makedirs(d,exist_ok=True); opt=next((k[8:].split() for k in g if k.startswith('options')),[])
    src=next((v for k,v in g.items() if k.startswith('status') or k=='stops' or k.startswith('not') and v.strip()),None)
    for k,v in g.items():
        if k.startswith('file '): open(d+'/'+k[5:],'w').write(v.rstrip('\n')+'\n')
    if not src: print(i,'no program'); continue
    open(d+'/a.cbl','w').write(src.rstrip('\n')+'\n')
    p=subprocess.run([B,'run','a.cbl','--dialect','RM']+opt,cwd=d,capture_output=True,text=True)
    e=[l for l in p.stderr.split('\n') if l and 'only assumed' not in l]
    want=g.get('out'); told=g.get('told','').split('\n')
    same = (p.returncode==0 and p.stdout.strip()==want.strip()) if want is not None and 'told' not in g else (p.returncode!=0 and all(x in p.stderr for x in told))
    print(i,'SAME' if same else 'OTHER',p.returncode,p.stdout.strip().replace('\n','/'),(e or [''])[0][:150])
