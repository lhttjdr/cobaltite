import types
from cases import P
s=open('model.py').read()
M=[('dialect Micro Focus',"if not dialect.startswith('MF'): return []","pass"),
('DIALECT"RM" silent','\'DIALECT"RM"\' in sets or ',''),('EBCDIC'," or 'ENTCOBOL' in sets or 'EBCDIC' in sets",''),
('RECMODE',"if m and m[1]!='F': return []","pass"),('LINAGE, REPORT','linage|report|',''),('RECORDING MODE V','recording mode v|',''),('RECORD VARYING','|varying',''),
('ORGANIZATION LINE',"'line' in org or ",''),('RM"ANSI" BINARY',"binary and ansi or ",''),('SEQUENTIAL"LINE", RM'," or lines and not record and not binary",''),('RECORD keeps it (LINE)',"lines and not record and","lines and"),('BINARY keeps it (LINE)',"not record and not binary: return False\n        if re.match(r'(external","not record: return False\n        if re.match(r'(external"),
('PRINTER, LINE ADVANCING',"if re.match(r'(external |dynamic )?(printer|line advancing)',a): return False","pass"),('SEQUENTIAL"ADVANCING"',"if adv and not record and not binary: return False","pass"),('RECORD keeps it (ADVANCING)',"adv and not record and","adv and"),('BINARY keeps it (ADVANCING)',"if adv and not record and not binary","if adv and not record"),
('KEYBOARD, DISPLAY',"if disagree and re","if False and re"),('KEYBOARD only in these versions',"if disagree and re","if re"),
('OCCURS DEPENDING ON',"if f['odo'] and 'recording mode f' not in fd: return False","pass"),('RECORDING MODE F lets it',"f['odo'] and 'recording mode f' not in fd","f['odo']"),
('process',"if starts and n[:1] in ('<','>','|'): return True","pass"),('process not in level 10',"starts and n[:1]","n[:1]"),('device names',"if bare in DET or re.fullmatch(r'(COM|LPT)\\d+',bare): return True","pass"),('LPT1 in a folder',"if n.split('/')[-1].upper() in ('LPT1','LPT2'): return True","pass"),('/dev',"return p=='/dev' or p.startswith('/dev/')","return False"),('.. in /dev',"p=posixpath.normpath(n)","p=n"),('spaces at the end',"n=n.rstrip(' \\0')","n=n"),
('FILE-ID before ASSIGN',"n=i[1] if i else","n="),('hyphen in EXTERNAL',".split('-')[-1]",""),
('GLOBAL only',"(p==own or 'global' in f['fd'])","True"),('qualifier',"(not q or q==f['name'])","True"),
('EXTERNAL together',"g is f or ext(f) and ext(g)==ext(f)","g is f"),('EXTERNAL case',"f['name'].upper() if","f['name'] if"),('all descriptions',"all(map(on_disk,group))","on_disk(f)"),
('the phrase somewhere',"any(h and any(g is x for x in group) for _,g,h in ws) and ",""),('own words',"re.match(r'\\s*(before|after)\\b',m[4])","'after' in m[3]+m[4] or 'before' in m[4]")]
for name,a,b in M:
    assert s.count(a)>=1,(name,a)
    m=types.ModuleType('m'); exec(s.replace(a,b,1),m.__dict__); red=[]; e=0
    for row,lab,d,args,src,exp in P:
        lines=src.split('\n'); want=[k for k,l in enumerate(lines,1) if any(f'"{x}"' in l and 'write r' in l and 'procedure' not in l for x in exp)]
        try: ok=m.told(src,d)==want
        except Exception: ok=False
        if not ok: red.append(f'FILES-{row} {lab}')
    print(f'{name}\t{len(red)} red\t{"; ".join(red[:3])}')
