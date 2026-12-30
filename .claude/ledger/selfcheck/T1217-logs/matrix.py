import re
p='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1217-matrix.tsv'
L=[l.split('\t') for l in open(p,encoding='utf8').read().split('\n') if l]; h=L[0]
if h[-1]!='rows': 
    at=h.index('rows'); L=[l+['']*(len(h)-len(l)) for l in L]; L=[l[:at]+l[at+1:]+[l[at]] for l in L]
O={'b1':1170,'a1':1171,'b2':1172,'aitem':1173,'a2':1173,'bpage':1174,'apage':1175,'a0':1176,'b0':1177}
def order(o):
    m=re.match(r'plain, (BEFORE|AFTER) (\w+), plain$',o)
    if m: k=m[1][0].lower()+m[2].lower()
    else:
        m=re.search(r'plain-([ab]\w+)$',o); k=m[1] if m else None
    return O.get(k)
left=[]
for l in L[1:]:
    a,f,o,r=l[0],l[1],l[2],l[-1]; n=None
    if r.startswith('none') or 'slice 4' in r: 
        if 'slice 4' in r: l[-1]='none: UFI042, slice 4 of the study; today: refused by default'
        continue
    if a=='PRINTER with a name' or a=='LINE ADVANCING FILE' or 'SEQUENTIAL-ADVANCING' in f: n='FILES-1196, 945, 946: a branch of its own, which reads neither value'
    elif 'LINE SEQUENTIAL' in f or 'SEQUENTIAL-LINE' in f: n='FILES-1209, 653 to 657, 710'
    elif re.search('MODE V|RECMODE|VARYING',f): n={'R"':0}.get('') or ('FILES-1194' if 'never' in o else 'FILES-119%d'%(3 if 'VARYING' in f else 2 if 'RECMODE' in f else 1))+(': the same branch for every order' if o!='plain, BEFORE 1, plain' else '')
    elif re.search('several lengths|4 TO 8',f): n='FILES-118%d'%(7 if 'MODE F' in f else 8 if '4 TO 8' in f else 6)+(', 1189' if 'plain' in o else '')+(', 1182, 1190' if 'never' in o else '')+(', with FILES-%d for the order'%order(o) if order(o) else '')
    elif 'two programs' in o: n='FILES-1201 to 1203, 422, 424, 1206'
    elif 'EXTERNAL in one' in o: n='FILES-1171: the same path as a file of its own; 1202'
    elif o.startswith('GLOBAL'): n='FILES-1199, 1200'
    elif 'C01' in o: n='FILES-1181'
    elif 'LINAGE' in o: n='FILES-1195'
    elif 'OPEN EXTEND' in o: n='FILES-1184'
    elif 'never reached' in o: n='FILES-1182'
    elif 'WRITE FROM' in o: n='FILES-1183, 1173'
    elif 'two plain' in o: n='FILES-1171, 1182'
    elif 'SORT GIVING' in o: n='none: refused where the file is written with the phrase (ir/files.rs:41), as today'
    elif 'same SELECT' in o: n='none: refused before the run, D4, as today'
    elif 'read back' in o: n='FILES-1198'
    elif 'RECORDING MODE V' in o: n='FILES-1191'
    elif 'two' in o and 'length' in o: n='FILES-1186'
    elif o in('b1-plain',): n='FILES-1179'
    elif o in('a1-plain',): n='FILES-1180'
    elif order(o): n='FILES-%d'%order(o)
    elif o.startswith(('all-','AFTER 1, AFTER 1')): n='FILES-1185'
    elif 'only' in o or o=='plain, plain': n='FILES-470: no phrase in the program, organization not changed'
    elif 'platform' in f: n='none: no page tells other bytes for Windows; the same code, slice 3 of the study'
    elif a.startswith('a word'): n='none: how the file is named does not matter; FILES-1171'
    if n is None and 'two lengths' in o: n='FILES-1186'
    if n: l[-1]=n
    else: left.append((a,f,o,r))
X=[('literal','CHARSET"EBCDIC", fixed','plain, AFTER 1, plain','\\nAA  \\nBB  \\nCC  \\n','same','refused','plain records alone, ASCII as today','','','FILES-1197'),
('literal','OCCURS DEPENDING ON, fixed','plain; phrase never reached','\\nAB\\n','same','same','the record area','','','FILES-1190'),
('literal','EXTERNAL, records of 4 and 8','plain in the first, BEFORE 1 in the second program','UFI052','same','refused','the record area','','','FILES-1203'),
('literal','EXTERNAL, RECORDING MODE V','the same','UFI052','same','refused','the same (D6)','','','FILES-422, 424'),
('literal','GnuCOBOL','plain, AFTER 1, plain','AA  \\nBB  CC  \\n','same','same','the same (cobc 3.2)','','','FILES-1207'),
('literal','IBM','plain, AFTER 1, plain','\\nAA  \\nBB  \\nCC  \\n','same','same','the same','','','FILES-1208'),
('literal','ISO 1985, RM/COBOL','plain, AFTER 1, plain','next-line (read: ISO1985.toml:101, RM-run.toml:174)','same','same','the same','','','FILES-1208: the same value and code'),
('any','any','check, lint, graph, formatter','nothing about bytes','n/a','n/a','the same','','','none: they do not read the value')]
have={tuple(l[:3]) for l in L}
L+= [list(x) for x in X if x[:3] not in have]
open(p,'w',encoding='utf8').write('\n'.join('\t'.join(l) for l in L)+'\n'); print(len(L)-1,left)
print([l[:3] for l in L[1:] if not l[-1].strip() or l[-1].startswith('open')][:9])
