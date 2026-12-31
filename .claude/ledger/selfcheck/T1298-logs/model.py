"""The rule of design/files.md, "FIL003", over the text of the trial programs: which plain WRITEs are told."""
import re, posixpath
DET={':BB',':CE',':CI',':CO',':LP','AUX','CON','ERR','LPT','LST','NUL','PRN','PUN','RDR','STDERR','STDIN','STDOUT'}
def is_device_name(n,starts=True):
    n=n.rstrip(' \0')
    if starts and n[:1] in ('<','>','|'): return True
    bare=(n[:-1] if n.endswith(':') else n).upper()
    if bare in DET or re.fullmatch(r'(COM|LPT)\d+',bare): return True
    if n.split('/')[-1].upper() in ('LPT1','LPT2'): return True
    if n.startswith('/'):
        p=posixpath.normpath(n); p='/'+p.lstrip('/')
        return p=='/dev' or p.startswith('/dev/')
    return False
def programs(src):
    out=[];stack=[];at=None
    for i,l in enumerate(src.split('\n'),1):
        s=l.strip()
        unit=re.match(r'(program|class|method)-id\. ("?[\w-]+"?)',s)
        if unit and unit[1]!='program' : s='program-id. '+unit[2].strip('"')+'.'
        if re.match(r'program-id\.',s):
            at={'name':s.split('.')[1].split()[0],'parent':stack[-1] if stack else None,'files':{},'writes':[],'lines':[]}
            at['id']=len(out); out.append(at); stack.append(at['id']); fd=None
        elif re.match(r'end (program|class|method)',s): stack.pop(); at=out[stack[-1]] if stack else None
        elif at is None: continue
        elif s.startswith('select '):
            m=re.match(r'select (?:optional )?(\S+) assign to (.*?)\.$',s); at['files'][m[1]]={'name':m[1],'assign':m[2],'fd':'','recs':[],'odo':False,'p':at['id']}
        elif s.startswith('fd '):
            m=re.match(r'fd (\S+?)\.?( .*)?$',s); fd=at['files'][m[1]]; fd['fd']=(m[2] or '').rstrip('.')
        elif s.startswith('working-storage'): fd=None
        elif s.startswith('01 ') and fd is not None:
            fd['recs']+=re.findall(r'\b01 (\S+?)[ .]',s); fd['odo']|='depending' in s
        for m in re.finditer(r'\bwrite (\S+)( of \S+)?((?: from \S+)?)(.*?)(?=\bwrite\b|\bmove\b|\bclose\b|\bend-perform\b|$)',s):
            if 'procedure' in s: continue
            at['writes'].append((i,m[1].rstrip('.'),(m[2] or '')[4:],bool(re.match(r'\s*(before|after)\b',m[4])),'before' in m[4]))
    return out
def told(src,dialect):
    if not dialect.startswith('MF'): return []
    up=src.upper(); sets=' '.join(re.findall(r'^\$SET (.*)$',up,re.M))
    if 'DIALECT"RM"' in sets or 'ENTCOBOL' in sets or 'EBCDIC' in sets: return []
    m=re.search(r'RECMODE"(\w+)"',sets)
    if m and m[1]!='F': return []
    lines=bool(re.search(r'SEQUENTIAL"LINE"|\bRM\b(?!")',sets)); ansi='RM"ANSI"' in sets; adv='SEQUENTIAL"ADVANCING"' in sets
    disagree=dialect in('MF:OC-4.1','MF:SX-2.0','MF:SX-4.0-SP2','MF:SX-5.0')
    ps=programs(src)
    def find(p,rec,q):
        own=p
        while p is not None:
            for f in ps[p]['files'].values():
                if rec in f['recs'] and (not q or q==f['name']) and (p==own or 'global' in f['fd']): return f
            p=ps[p]['parent']
    def ext(f): return f['name'].upper() if 'external' in f['fd'] else None
    def on_disk(f):
        a,fd=f['assign'],f['fd']
        org=(re.search(r'organization (.*)',a) or [None,''])[1]; a=re.sub(r' organization.*','',a)
        if re.search('indexed|relative|linage|report|recording mode v|varying',org+fd): return False
        record='record' in org; binary='binary' in org
        if 'line' in org or binary and ansi or lines and not record and not binary: return False
        if re.match(r'(external |dynamic )?(printer|line advancing)',a): return False
        if adv and not record and not binary: return False
        if disagree and re.match(r'(external |dynamic )?(keyboard|display) ',a): return False
        if f['odo'] and 'recording mode f' not in fd: return False
        i=re.search(r'value of file-id (\S+|"[^"]*")',fd)
        n=i[1] if i else re.sub(r'^(external|dynamic|disk file|disk|file|keyboard|display)( |$)','',a).strip() or f['name']
        if n.startswith('"'): return not is_device_name(n.strip('"'),dialect not in ('MF:OC-4.1','MF:COBOL-3.2','MF:LEVEL-10'))
        if a.startswith('external ') and not i or n==f['name']: return not is_device_name(n.upper().split('-')[-1])
        return True
    ws=[(l,find(p['id'],r,q),ph) for p in ps for l,r,q,ph,_ in p['writes']]
    out=[]
    for l,f,ph in ws:
        if ph or f is None: continue
        group=[g for p in ps for g in p['files'].values() if g is f or ext(f) and ext(g)==ext(f)]
        if any(h and any(g is x for x in group) for _,g,h in ws) and all(map(on_disk,group)): out.append(l)
    return out

def offers(assign,fd):
    """Whether the text names LINE ADVANCING FILE: ASSIGN has a name and no device word, and the file is not EXTERNAL."""
    a=re.sub(r' organization.*','',assign)
    return not re.match(r'(external |dynamic )?(disk|file|keyboard|display|printer|line advancing|reel|unit|multiple)',a) and 'external' not in fd
