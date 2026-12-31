import re,glob,os,hashlib,html,difflib
B='/home/demo/Workspaces/koopa-rs/reference/micro-focus/'
def text(p):
    s=open(p,encoding='utf8',errors='replace').read(); s=re.sub(r'<(script|style)\b.*?</\1>','',s,flags=re.S)
    return re.sub(r'\s+',' ',html.unescape(re.sub(r'<[^>]+>',' ',s))).strip()
u=text(B+'visual-cobol-10.0-en/orn0QZ4XgkL2ETAB_kfGIw.html'); print('USAGE 10.0 en',len(u))
for d in ('visual-cobol-12.0-en','enterprise-developer-12.0-en','visual-cobol-11.0-en','visual-cobol-9.0-en','visual-cobol-8.0-en'):
    for p in glob.glob(B+d+'/**/*.htm*',recursive=True):
        t=text(p)
        if 'COMPUTATIONAL-X' in t and 'POINTER' in t and 'SYNCHRONIZED' in t and len(t)>6000 and ('USAGE Clause' in t[:400] or 'USAGE' in t[:200]):
            r=difflib.SequenceMatcher(None,u.split(),t.split(),autojunk=False); print(d,os.path.basename(p),len(t),round(r.ratio(),4))
            for op,a,b,c,e in r.get_opcodes():
                if op!='equal': print('    ',op,'|',' '.join(u.split()[a:b])[:260],'|',' '.join(t.split()[c:e])[:260])
print()
ids='HRCDRHCDIR61 HRCDRHCDIR1T HRCDRHCDIR83 HRCDRHCDIR21 HRCDRHCDIR3T HRLHLHPDF40G HRLHLHPDF40N HRLHLHPDF40Q HRLHLHPDF402 HRLHLHCLANU935 HRLHLHCLANU943 HRLHLHEDBC0N HRLHLHEDBC0O'.split()
h=lambda p: hashlib.sha256(open(p,'rb').read()).hexdigest()[:8] if os.path.exists(p) else '-'
for b in ('enterprise-developer','visual-cobol'):
    for i in ids: print(b[:2],i,{v:h(f'{B}{b}-{v}-ja/{i}.html') for v in ('8.0','9.0','10.0','11.0')}, 'text 8=9:', (lambda a,c: a==c)(*[text(f'{B}{b}-{v}-ja/{i}.html') if os.path.exists(f'{B}{b}-{v}-ja/{i}.html') else None for v in ('8.0','9.0')]))
