import json,re,sys,os,subprocess,glob,html,time,difflib
M='zDdr5T1zcWtSWe2Dz9ygsA'; B='/home/demo/Workspaces/koopa-rs/reference/micro-focus/'
d=json.load(open('toc.json')); out=[]
def w(n,p=''):
    for x in n: out.append((x.get('contentId'),x.get('title') or '',p)); w(x.get('children') or [],p+'/'+(x.get('title') or ''))
w(d if isinstance(d,list) else d.get('toc',d.get('children',[])))
def text(s):
    s=re.sub(r'<(script|style|title)\b.*?</\1>','',s,flags=re.S); return re.sub(r'\s+',' ',html.unescape(re.sub(r'<[^>]+>',' ',s))).strip()
want=[(r'SIGN$','Compiler Directives - Alphabetical'),(r'CHARSET$','Alphabetical'),(r'MFSYNC$','Alphabetical'),(r'COMP-6$','Alphabetical'),(r'INTLEVEL$','Alphabetical'),(r'IBMCOMP$','Alphabetical'),(r'ODOSLIDE$','Alphabetical'),
 (r'The SYNCHRONIZED Clause$','Data Division'),(r'The PICTURE Clause$','Part 2'),(r'Intrinsic.*[Bb]oundar','.'),(r'COMPUTATIONAL-X','.'),(r'.*(Skeleton|SKELETON)','Data'),(r'The (PICTURE|USAGE) Clause \(DBCS\)$','Double-Byte Character Set Support')]
twelve={}
for p in glob.glob(B+'visual-cobol-12.0-en/*.htm*'):
    s=open(p,encoding='utf8',errors='replace').read(); t=re.search(r'<title>(.*?)</title>',s,re.S)
    if t: twelve.setdefault(re.sub(r'\s*\|.*','',html.unescape(t.group(1))).strip().lower(),[]).append((os.path.basename(p),text(s)))
os.makedirs('ten',exist_ok=True); seen=set()
for a,b in want:
    hits=[(c,t,p) for c,t,p in out if re.match(a,t) and re.search(b,p)]
    print('##',a,len(hits))
    for c,t,p in hits:
        if c in seen: continue
        seen.add(c); f=f'ten/{c}.html'
        if not os.path.exists(f): r=subprocess.run(['curl','-sS','-m','30','-o',f,'-w','%{http_code}',f'https://docs.rocketsoftware.com/api/khub/maps/{M}/topics/{c}/content'],capture_output=True,text=True); time.sleep(.4)
        x=text(open(f,encoding='utf8',errors='replace').read()); best=max(((difflib.SequenceMatcher(None,x.split(),y.split(),autojunk=False).ratio(),q,y) for q,y in twelve.get(t.lower(),[])),default=(0,'-',''))
        print('  ',c,'|',t,'|',p[-60:],'|',len(x),'| 12.0:',best[1],round(best[0],4))
        if .5<best[0]<1:
            u,v=x.split(),best[2].split()
            for op,i,j,k,l in difflib.SequenceMatcher(None,u,v,autojunk=False).get_opcodes():
                if op!='equal': print('       ',op,'|',' '.join(u[i:j])[:200],'|',' '.join(v[k:l])[:200])
