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
X0=[('literal','CHARSET"EBCDIC", fixed','plain, AFTER 1, plain','\\nAA  \\nBB  \\nCC  \\n','same','refused','plain records alone, ASCII as today','','','FILES-1197'),
('literal','OCCURS DEPENDING ON, fixed','plain; phrase never reached','\\nAB\\n','same','same','the record area','','','FILES-1190'),
('literal','EXTERNAL, records of 4 and 8','plain in the first, BEFORE 1 in the second program','UFI052','same','refused','the record area','','','FILES-1203'),
('literal','EXTERNAL, RECORDING MODE V','the same','UFI052','same','refused','the same (D6)','','','FILES-422, 424'),
('literal','GnuCOBOL','plain, AFTER 1, plain','AA  \\nBB  CC  \\n','same','same','the same (cobc 3.2)','','','FILES-1207'),
('literal','IBM','plain, AFTER 1, plain','\\nAA  \\nBB  \\nCC  \\n','same','same','the same','','','FILES-1208'),
('literal','ISO 1985, RM/COBOL','plain, AFTER 1, plain','next-line (read: ISO1985.toml:101, RM-run.toml:174)','same','same','the same','','','FILES-1208: the same value and code'),
('any','any','check, lint, graph, formatter','nothing about bytes','n/a','n/a','the same','','','none: they do not read the value')]
have={tuple(l[:3]) for l in L}
L+= [list(x) for x in X0 if x[:3] not in have]
L=[l for l in L if not (l[1] in ('GnuCOBOL','IBM','ISO 1985, RM/COBOL') or 'CHARSET' in l[1] or 'ENTCOBOL' in l[1] or l[1].startswith(('EXTERNAL,','ASSIGN:','RECMODE:','two SELECTs','OCCURS')))]
T={l.split('\t')[0]:l.split('\t') for l in open('today.tsv',encoding='utf8').read().split('\n') if l}
W={}
import make
for r in make.rows: W[r[0]]=r[2]
def cell(a,f,o,n,more=''):
    t=T['FILES-%d'%n]; L.append([a,f,o,t[1] if t[1]!='-' else t[2].split('~')[0][:60],'same' if t[3]==t[1] else t[3],'same' if t[4]==t[1] else t[4],W['FILES-%d'%n][:160],'','','FILES-%d%s'%(n,more)])
ORD=[('plain, BEFORE 1, plain',''),('plain, AFTER 1, plain',', with FILES-1171 for the order'),('plain, AFTER PAGE, plain',', with FILES-1175 for the order'),('AFTER 1, plain',', with FILES-1180 for the order'),('plain, plain; phrase never reached',', with FILES-1182 for the order')]
X=[]
for a,f,n in [('item','ASSIGN: item',1213),('DYNAMIC item','ASSIGN: DYNAMIC',1214),('EXTERNAL word','ASSIGN: EXTERNAL',1215),('DISK','ASSIGN: DISK without a name',1216),('DISK','ASSIGN: VALUE OF FILE-ID',1217),('literal','OCCURS DEPENDING ON, RECORDING MODE F',1212)]:
    for o,m in ORD: cell(a,f,o,n,m)
KEPT=[(o,'' if not i else ': one branch for all orders, decided before the statements') for i,(o,m) in enumerate(ORD)]
for a,f,n in [('PRINTER-1','ASSIGN: PRINTER-1 without a name',1218),('"LPT1"','ASSIGN: name of a printer, UNIX',1219),('":CO:"','ASSIGN: standard output',1220),('"/dev/stdout"','ASSIGN: special file',1221),('">cat > f.dat"','ASSIGN: process',1222),('literal','RECMODE: "OSVS", 4 and 8',1204),('literal','RECMODE: "RMCOBOL", 4 TO 8',1205),('literal','RECMODE: by DIALECT"ENTCOBOL", ENTCOBOL, one length, EBCDIC',1210),('literal','OCCURS DEPENDING ON, no RECORDING MODE',1211),('literal','CHARSET"EBCDIC", fixed',1197)]:
    for o,m in KEPT: cell(a,f,o,n,m)
none=lambda a,f,t,w: L.append([a,f,'any',t,'same','same','as today','','','none: '+w])
none('PRINTER','ASSIGN: PRINTER without a name','printer file LPT1 on UNIX, refused on Windows (tried)','the organization is line advancing, FILES-1218 the same branch')
none('PRINTER item','ASSIGN: PRINTER and an item','printer file (tried)','the same branch as FILES-1196')
none('"LPT1:", "LST:"','ASSIGN: device names with a colon','refused at OPEN (tried)','nothing is written')
none('":CO:"','ASSIGN: standard output, Windows','as on UNIX (tried)','the same code as FILES-1220')
none('"|cat"','ASSIGN: two-way pipe','refused at OPEN OUTPUT (tried)','nothing is written')
none('DISPLAY','ASSIGN: DISPLAY','refused before the run (tried)','nothing is written')
none('literal','RECMODE: other values (VSC21 to VSC24, COB370, MVS, OS390)','no RecordLengths::Fixed (read: directives/MF.toml, RECMODE)','the branch of FILES-1204')
none('literal','RECMODE: "V" with RECORDING MODE F','fixed format, as today','not in the narrow rule: RECMODE has to be F; the branch of FILES-1192')
none('literal','DIALECT"RM", FILETYPE"4", DATACOMPRESS"1"','refused before the run (tried)','nothing is written')
none('literal','DIALECT"ACU", MS, LOCK MODE','as without (tried)','not asked by the rule: FILES-1170')
for o,n in [('phrase in the V program, first; plain in the fixed one',1225),('phrase in the fixed program, first; plain in the V one',1226),('plain in the fixed program, first; phrase in the V one',1227),('plain in the V program, first; phrase in the fixed one',1228),('both V',None),('both fixed, one length: plain first',1201),('both fixed, one length: phrase first',1202),('both fixed, 4 and 8',1203),('both fixed, the plain program also reads',1206),('both fixed, on ":CO:"',1229)]:
    if n: cell('literal','EXTERNAL, two programs',o,n)
    else: L.append(['literal','EXTERNAL, two programs',o,'UFI052 (tried)','same','refused','as today','','','FILES-422, 424'])
cell('literal','OCCURS DEPENDING ON, RECORDING MODE F','plain alone; phrase never reached',1190)
L=[l for l in L if not (l[1]=='fixed, one length (4)' and l[2]=='AFTER 1, plain, AFTER 1')]
L.append(["literal","GnuCOBOL",'plain, AFTER 1, plain','AA  \\nBB  CC  \\n','same','same','the same (cobc 3.2)','','','FILES-1207'])
L.append(['literal','IBM','plain, AFTER 1, plain','\\nAA  \\nBB  \\nCC  \\n','same','same','the same','','','FILES-1208'])
L.append(['literal','ISO 1985, RM/COBOL','plain, AFTER 1, plain','next-line (read: ISO1985.toml:101, RM-run.toml:174)','read','read','the same','','','FILES-1208: the same value and code'])
cell('literal','fixed, one length (4)','AFTER 1, plain, AFTER 1',1178)
cell('literal','two SELECTs of one path','OUTPUT with the phrase, then EXTEND without',1223); cell('literal','two SELECTs of one path','OUTPUT without, then EXTEND with the phrase',1224)
L.append(['literal','two SELECTs of one path','OUTPUT with the phrase, then INPUT by the other','AA of the record (tried)','same','same','the records of 4 bytes','','','FILES-1198: the same reading, by another program'])

L=[list(x) for x in dict.fromkeys(tuple(l) for l in L)]
open(p,'w',encoding='utf8').write('\n'.join('\t'.join(l) for l in L)+'\n'); print(len(L)-1,left)
print([l[:3] for l in L[1:] if not l[-1].strip() or l[-1].startswith('open')][:9])
