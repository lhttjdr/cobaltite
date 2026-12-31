import re,io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open('make.py').read())
VERB=re.compile(r'\b(MOVE|ADD|PERFORM|DISPLAY|STOP|GOBACK|CALL|EXIT|USE|CONTINUE|COMMIT)\b')
for i,(p,dia,sit,src,o,st,ck,told) in E.items():
    f=list(P[p][2].values())[0].split('\n')
    free='FREE' in P[p][1]
    isd=lambda l:(l[:1] in 'Dd' and l[1:2]==' ') if free else l[6:7] in('D','d') or l[7:10]=='>>D'
    for c in ck:
        m=re.search(r'line (\d+)',c)
        if m and not isd(f[int(m[1])-1]): print(i,'no D line',m[1],repr(f[int(m[1])-1]))
        m=re.match(r'(\d+)[~:]',c)
        if m and not re.search(r'MOVE|P1\.',f[int(m[1])-1]): print(i,'finding at',repr(f[int(m[1])-1]))
    if st:
        own={int(x) for x in st if str(x).isdigit() and isinstance(x,int)}
        verbs={n+1 for n,l in enumerate(f) if VERB.search(re.sub(r'"[^"]*"','',l)) and l[6:7]!='*'}
        for n in own-verbs: print(i,'no verb in line',n,repr(f[n-1]))
        for n in verbs-own:
            if not isd(f[n-1]): print(i,'verb not listed',n,repr(f[n-1]))
        # D lines which are text and shown must fit the output
        for n in own:
            if isd(f[n-1]) and o and (m:=re.search(r'DISPLAY "(\w+)"',f[n-1])) and m[1] not in o.split() and i not in('026','037','028','029'): print(i,'text but not shown',n)
        for n in verbs-own:
            if isd(f[n-1]) and o and (m:=re.search(r'DISPLAY "(\w+)"',f[n-1])) and m[1] in o.split(): print(i,'shown but not text',n)
