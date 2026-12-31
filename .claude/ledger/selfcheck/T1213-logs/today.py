# python3 -I today.py [ids]: each program today with run, compiled, Java, check, lint and the graph; cobc for GC. Writes today.tsv, cobc.tsv
import subprocess,os,sys,shutil,gzip,json,re,concurrent.futures as cf
B=os.path.dirname(os.path.abspath(__file__)); exec(open(B+'/programs.py').read())
R='/home/demo/Workspaces/koopa-rs'; C=R+'/target/debug/cobaltite'
def r(a,cwd,t=300,env=None):
    try: o=subprocess.run(a,cwd=cwd,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=t,env=env)
    except subprocess.TimeoutExpired: return 'timeout'
    s=[l for l in (o.stdout+o.stderr).split('\n') if l.strip() and not l.startswith('What the program')]
    return re.sub(r'/home/\S*/','','|'.join(s)).replace('\t',' ')[:260]+' [%d]'%o.returncode
def one(k):
    i,dia=k; ds,o,files=P[i]; w=B+'/w/%s-%s'%(i,dia.replace(':','_')); shutil.rmtree(w,ignore_errors=True); os.makedirs(w)
    for n,t in files.items(): open(w+'/'+n,'w').write(t)
    f=next(iter(files)); D=['--dialect',dia]; out=[i,dia]
    if f.endswith('.cpy') or dia=='HITACHI': out+=['n/a']*3
    else:
        out.append(r([C,'run',*D,*o,f],w)); c=r([C,'compile',*D,*o,f,'-o','x.bin'],w); out.append(r(['./x.bin'],w) if c.endswith('[0]') else c)
        s=subprocess.run([R+'/tools/dev/try.sh',f,*D,*o],cwd=w,capture_output=True,text=True).stdout; j=s.split('== java')[-1].strip().replace('\n','|'); out.append(re.sub(r'/home/\S*/','',j)[:200])
    out+= [r([C,v,*D,*o,f],w) for v in('check','lint')]
    q=w+'/pj'; os.makedirs(q)
    for n,t in files.items(): open(q+'/'+n,'w').write(t)
    nm={'MF':'mf','IBM':'ibm','GC':'gc','RM':'rm','ISO:1985':'iso:1985','HITACHI':'hitachi'}[dia]
    open(q+'/cobaltite.toml','w').write('[project]\nsources = ["."]\n[source]\ndialect = "%s"\n%s[copybooks]\nexpand = %s\n'%(nm,'format = "free"\n' if 'FREE' in o else '','true' if '--preprocess' in o else 'false'))
    g=r([C,'analyze','--compress','none','-o',w+'/g'],q)
    try:
        st=sorted((x['properties'].get('line'),x['properties'].get('verb') or x['properties'].get('kind')) for x in map(json.loads,open(w+'/g/graph.ndjson')) if 'Statement' in x.get('labels',[]))
        m=json.load(open(w+'/g/manifest.json')); wn=[y['text'][:90] for u in m['units'].values() for y in u.get('warnings',[])] if isinstance(m['units'],dict) else [y['text'][:90] for u in m['units'] for y in u.get('warnings',[])]
        out.append(' '.join('%s:%s'%x for x in st)+(' WARN '+'|'.join(wn) if wn else ''))
    except Exception as e: out.append('ERR %r %s'%(e,g[:120]))
    if dia=='GC' and not f.endswith('.cpy'):
        out.append(r(['cobc','-x',*(['-free'] if 'FREE' in o else ['-fixed']),'-I','.','-o','c.bin',f],w)); out.append(r(['./c.bin'],w,env={**os.environ,'LD_LIBRARY_PATH':'/home/demo/.local/share/mise/installs/nix-gnucobol/latest/.mise-nix/r/AAAAM-gnucobol-3.2-lib/lib'}) if os.path.exists(w+'/c.bin') else 'no program')
    return out
ks=[(i,x) for i in P if len(sys.argv)<2 or i in sys.argv[1:] for x in P[i][0]]
with cf.ThreadPoolExecutor(3) as ex: L=list(ex.map(one,ks))
if len(sys.argv)<2: open(B+'/today.tsv','w').write('\n'.join('\t'.join(l) for l in L)+'\n')
for l in L: print(' ## '.join(l))
