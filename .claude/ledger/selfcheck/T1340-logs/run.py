# run.py <cobaltite> <run|compile> : each case with MUT=off (as main) and with the rule; what differs
import json,sys,subprocess,os,re,shutil,concurrent.futures as cf
exe,way=sys.argv[1:3]; only=sys.argv[3:]
W=os.path.abspath('w-'+way); shutil.rmtree(W,ignore_errors=True)
def once(k,mut):
    d=f'{W}/{mut or "on"}/{k["id"]}'; os.makedirs(d); open(d+'/M.cbl','w').write(k['src'])
    if k['input']: open(d+'/in.toml','w').write(k['input'])
    dia='MF'; opt=k['opt'].split()
    if opt[:1]==['DIALECT']: dia,opt=opt[1],[]
    o=['--format','FREE','--dialect',dia,*opt]; env=dict(os.environ)
    if mut: env['MUT']=mut
    if way=='run': r=subprocess.run([exe,'run',*o,*(['--input','in.toml'] if k['input'] else []),'M.cbl'],cwd=d,capture_output=True,text=True,errors='replace',input=k['stdin'],env=env)
    else:
        r=subprocess.run([exe,'compile',*o,'-o','p','M.cbl'],cwd=d,capture_output=True,text=True,env=env)
        if r.returncode==0:
            if k['input']: env['COBALTITE_INPUT']='in.toml'
            r=subprocess.run(['./p'],cwd=d,env=env,capture_output=True,text=True,errors='replace',input=k['stdin'])
    told=re.findall(r'^.*?(\d+):\d+.*?warning: (.*?) is used, with bytes of the LOCAL|^warning: (.*?) is used, with bytes of the LOCAL',r.stderr,re.M)
    t=[l for l in r.stderr.splitlines() if 'with bytes of the LOCAL-STORAGE' in l]
    names=[re.search(r'(?:warning: )?(\S+|\(line of a report\)) is used, with',l).group(1) for l in t]
    where=[(m.group(0) if (m:=re.match(r'\S*?:\d+:\d+',l)) else '')+' '+n for l,n in zip(t,names)]
    rest=[l for l in r.stderr.splitlines() if l not in t and 'only assumed' not in l]
    return r.returncode,r.stdout,rest,names,where,t
def go(k):
    a,b=once(k,'off'),once(k,''); return k,a,b
cs=[k for k in json.load(open('cases.json')) if not only or any(k['id'].startswith(o) for o in only)]
bad=0; dump={}
with cf.ThreadPoolExecutor(int(os.environ.get('J','4'))) as p:
    for k,a,b in p.map(go,cs):
        same=a[:3]==b[:3]; right=k['told'] is None or b[3]==k['told']; st=k['stops'] is None and (a[0]==0 or k['exit']) or k['stops'] is not None and any(k['stops'] in l for l in a[2])
        dump[k['id']]=dict(status=b[0],out=b[1],told=b[4],main=[a[0],a[1],a[2][-1:]])
        f=('ok  ' if same and right and st and k['told'] is not None else 'LOOK')
        bad+=f!='ok  '
        print(f,k['id'],'status',b[0],'told',b[4],'' if right else 'expected '+str(k['told']),'' if same else 'CHANGED main '+repr(a[:3])[:260]+' now '+repr(b[:3])[:260],'' if f=='ok  ' else repr(b[1][-120:])+' '+repr(b[2][-1:])[:200])
json.dump(dump,open(f'dump-{way}.json','w'),indent=1)
print(way,len(cs)-bad,'of',len(cs))
