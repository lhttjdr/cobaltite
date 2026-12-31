import re,subprocess,sys; sys.path.insert(0,'.')
import gen3
def words(l): return [w.upper() for w in re.findall(r'"[^"]*"|==|[\w-]+|\.',re.sub(r'\*>.*','',l[7:72]))]
def first(l):
    w=[x for x in words(l) if x!='.']; return w[0] if w else None
def model(text,d):
    lines=text.split('\n'); on=False; gap=None; inpar=False; kinds=''; owner=last=None
    def look(i):
        for l in lines[i:]:
            if len(l)<8 or l[6] in '*/' or first(l) is None: continue
            if first(l)=='OBJECT-COMPUTER': return True
            if l[6]!='D': return False
        return False
    for i,l in enumerate(lines):
        if len(l)<8 or l[6] in '*/': continue
        if l[6]=='D':
            if on and gap=='open': gap='before' if look(i) else None
            t=on and (gap is None or first(l)=='OBJECT-COMPUTER'); kinds+='T' if t else 'C'
            if not t: continue
        prev=''; name=pseudo=False
        for x in words(l):
            if x=='==': pseudo=not pseudo; continue
            if pseudo: continue
            if x=='SOURCE-COMPUTER': inpar=True
            elif x=='OBJECT-COMPUTER': inpar=False; gap=None
            elif x=='MODE' and prev=='DEBUGGING' and inpar and not on: on=True; owner=last; gap='open' if d=='RM' else None
            elif prev=='PROGRAM-ID' and x!='.': last=x
            elif name and x==owner: on=False; gap=None; name=False
            elif prev=='END' and x=='PROGRAM': name=True
            if x!='.': prev=x
    return kinds
B='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
import os
bad=0
for x in gen3.C:
    k=iter(x['kinds']); o=[]
    for l in x['text'].split('\n'):
        if len(l)>6 and l[6]=='D': l=l[:6]+('*' if next(k)=='C' else ' ')+l[7:]
        o.append(l)
    os.makedirs(f"rows3/{x['i']}/shall",exist_ok=True); open(f"rows3/{x['i']}/shall/a.cbl",'w').write('\n'.join(o))
    for n,t in x['files']: open(f"rows3/{x['i']}/shall/{n}",'w').write(t)
    for d in x['d'].split():
        m=model(x['text'],d); same=m==x['kinds']; refused=bool(x['told']) and 'debugging line' in x['told'][0]
        bad+= same==refused
        r=''
        if x['runs']:
            p=subprocess.run([B,'run','a.cbl','--dialect',d]+(['--preprocess'] if x['pre'] else []),cwd=f"rows3/{x['i']}/shall",capture_output=True,text=True)
            got=p.stdout.strip(); r=f"written out: status {p.returncode} {got!r}, row {x['out']!r}"; bad+= bool(x['out']) and got!=x['out']
        print(f"DBL-{x['i']} {d}: model {m}, row {x['kinds']}: {'same' if same else 'DIFFERS, refused' if refused else 'DIFFERS'}; {r or 'not executed'}")
print('against the rows:',bad)
