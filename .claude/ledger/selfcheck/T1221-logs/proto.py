# proto.py <folder>...: the rules on lines of Java for statements, against run --coverage. A trial of the design, not the code.
import re,json,sys,os,collections
STOP=re.compile(r'^(if|else|for|while|do|try|return|throw|break|continue|case|default)\b'); BAD=re.compile(r'[{}?:]|->|&&|\|\|')
tot=collections.Counter(); wrong=[]
for d in sys.argv[1:]:
    try: x=open(d+'/jacoco.xml').read(); left=open(d+'/left.txt').read().split('\n'); run=json.load(open(d+'/run.json'))
    except OSError: tot['no files']+=1; continue
    whole=left[0].endswith(' whole'); rec={l for l in left[1:]}
    places=collections.defaultdict(set)
    for f,b in re.findall(r'<sourcefile name="([^"]+)">(.*?)</sourcefile>',x,re.S):
        if f.startswith(('Cobol','Unspec','Functions','HexF','Keyed')): continue
        text=open(d+'/classes/'+f,errors='replace').read(); src=['']+text.split('\n')
        cov={int(n):int(c)>0 for n,c in re.findall(r'<line nr="(\d+)" mi="\d+" ci="(\d+)"',b)}
        t=re.search(r'COBOL_LINES = \{(.*?)\};',text,re.S); ent=[(int(a),p) for a,p in re.findall(r'"(\d+) ([^"\\]+)\\n"',t[1])] if t else []
        # methods: members of a class, by indentation
        meth={}; ind=None; cur=None; k=[]
        for n,l in enumerate(src):
            s=len(l)-len(l.lstrip())
            if re.match(r'^\s*((public|private|static|final|abstract)\s+)*class ',l): k.append(s)
            elif k and cur is None and s==k[-1]+4 and l.rstrip().endswith('{') and '(' in l: cur=(n,s)
            if cur: meth[n]=cur[0]
            if cur and l==' '*cur[1]+'}': cur=None
            elif cur is None and k and l==' '*k[-1]+'}': k.pop()
        state={}; R={n for n in range(len(src)) if f'{f}:{n}' in rec}; RM={meth.get(n) for n in R}-{None}
        measured=any(cov.values())
        for n in cov:
            state[n]=1 if cov[n] or n in R else None if (not whole or not measured or meth.get(n) is None or meth[n] in RM) else 0
        for n in R:
            m=meth.get(n); end=n
            # the beginning of the statement of the recorded line, then whole statements before it
            i=n
            while i-1>(m or 0) and not re.search(r'[;{}]\s*$',src[i-1]): i-=1
            if any(BAD.search(re.sub(r'"(\\.|[^"\\])*"','""',l)) for l in src[i:n]) : continue
            for q in range(i,n):
                if q in cov: state[q]=1
            while whole and m is not None:
                j=i-1
                if j<=m or not src[j].rstrip().endswith(';'): break
                a=j
                while a-1>m and not re.search(r'[;{}]\s*$',src[a-1]): a-=1
                stm=[re.sub(r'"(\\.|[^"\\])*"','""',l) for l in src[a:j+1]]
                if any(BAD.search(l) for l in stm) or STOP.match(stm[0].strip()): break
                for q in range(a,j+1):
                    if q in cov: state[q]=1
                i=a
        for n,s in state.items():
            p=[q for a,q in ent if a<=n]
            if p and p[-1]!='-': places[p[-1]].add(s)
    count=collections.Counter()
    for p in run['programs']:
        for s in p['statements']: count[f"{s['position']['line']}:{s['position']['column']}"]+=s['count']
        for s in p['statements']:
            key=f"{s['position']['file'].split('/')[-1]}:{s['position']['line']}:{s['position']['column']}"
            st=next((v for k2,v in places.items() if k2.split('/')[-1]==key),None)
            told=None if not st else 1 if 1 in st else None if None in st else 0
            why='no code' if not st else 'not known' if told is None else str(told)
            tot[why]+=1
            if told is not None and told!=(s['count']>0): wrong.append((d,key,s['kind'],s['count'],told))
print(dict(tot)); print(len(wrong),'wrong'); [print(*w) for w in wrong[:40]]
