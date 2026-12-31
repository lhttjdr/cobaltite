import subprocess,os,sys,shutil
B,R=sys.argv[1:3]; W=os.getcwd(); cp=None
lits={'space':'"o.dat "','z':'z"o.dat"','x00':'"o.dat" & x"00"','myf':'"MYF "','myflow':'"myf "','stdout':'"stdout "','blank':'"  "','blankin':'"  "'}
for d in ['MF','IBM','ISO:1985','GC','HITACHI64']:
  for k,l in lits.items():
    f=f'{W}/{d.replace(":","-")}-{k}'; shutil.rmtree(f,ignore_errors=True); os.makedirs(f+'/j')
    st=' file status s' if k.startswith('blank') else ''
    body="open input f display s close f\n" if k=='blankin' else "open output f move 'ABCD' to r write r close f\n"+("display s\n" if st else '')
    open(f+'/m.cbl','w').write(f"identification division.\nprogram-id. M.\nenvironment division.\ninput-output section.\nfile-control.\nselect f assign to {l} organization sequential{st}.\ndata division.\nfile section.\nfd f.\n01 r pic x(4).\nworking-storage section.\n01 s pic xx.\nprocedure division.\n{body}goback.\n")
    a=['--format','FREE','--dialect',d]+(['--rules',R] if d.startswith('HIT') else [])
    def r(c): return subprocess.run(c,cwd=f+'/j',capture_output=True,text=True,stdin=subprocess.DEVNULL,env={**os.environ,'DD_myf':'mapped.dat','DD_MYF':'mapped.dat'})
    o=r([B,'java',*a,'../m.cbl','-o','.'])
    if o.returncode: print(d,k,'REFUSED',(o.stdout+o.stderr)[-160:].strip()); continue
    if cp is None:
        o=r(['bash','-c','javac -encoding UTF-8 -nowarn -d ../../rt *.java']); cp=W+'/rt'; 
        if o.returncode: print(o.stderr[:500]); sys.exit()
        try: os.remove(cp+'/M.class')
        except OSError: pass
    o=r(['javac','-encoding','UTF-8','-nowarn','-cp',cp,'-d','.','M.java'])
    o=r(['java','-cp','.:'+cp,'M'])
    fs=[x for x in os.listdir(f+'/j') if not x.endswith(('.java','.class'))]
    print(d,k,o.returncode,repr(o.stdout),o.stderr.strip()[:130],fs)
