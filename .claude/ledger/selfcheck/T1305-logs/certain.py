# certain.py: the rule of check against programs. A model of `chains::certain` by the text of the sources; beside it what run says at the CHAIN
# (the words which check has to tell) and what check --for tells today.
import re,os,subprocess,json
B='/home/demo/Workspaces/koopa-rs/target/debug/cobaltite'
F=os.path.expanduser('~/.cobaltite/scratch-moved/T1305-feas/c1/p/'); T=os.path.expanduser('~/.cobaltite/scratch-moved/T1369/two/')
open(T+'v1.cbl','w').write(open(T+'m3.cbl').read().replace(' USING A','')); 
open(T+'v0.cbl','w').write('IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\nDISPLAY "S".\nSTOP RUN.\nEND PROGRAM S.\n')
open(T+'v2.cbl','w').write(open(T+'m3.cbl').read().replace('CHAIN "S" USING A','MOVE "S" TO N\n CHAIN N').replace('01 A PIC','01 N PIC X(4).\n01 A PIC'))
open(T+'v3.cbl','w').write(open(T+'m1.cbl').read().replace('CHAIN "S" USING A A','IF A = 1 CHAIN "S" USING A A END-IF\n IF A = 2 CHAIN "S" USING A A END-IF\n CHAIN "S" USING A'))
P=[[F+n] for n in sorted(os.listdir(F)) if n.startswith('A-')]+[[T+x for x in l.split()] for l in ('m1.cbl s1.cbl','m2.cbl s1.cbl','m2.cbl s1.cbl t2.cbl','m3.cbl s1.cbl s2.cbl','m4.cbl s1.cbl','v1.cbl v0.cbl','v2.cbl v0.cbl','v3.cbl s1.cbl','c2.cbl','e1.cbl s1.cbl','e2.cbl')]
def model(files):
    s='\n'.join(open(f).read() for f in files); u=s.upper(); units=re.findall(r'PROGRAM-ID\. *(\w+).*?END PROGRAM',s,re.S)
    if 'EXTERNAL' in u: return 'none (refused before the run)'
    out=[]
    for m in re.finditer(r'(?i)CHAIN\s+(\S+?)(?:\s+USING\s+((?:(?!ON EXC|END-|STOP)[\w()]+\s*)+))?(?=[\s.])',s):
        name,ops=m[1],(m[2] or '').split()
        if name[0] not in '"\'': out.append('none (name in an item)'); continue
        name=name.strip('"\''); hits=[x for x in units if x.upper()==name.upper()]; ent=len(re.findall(r'(?i)ENTRY +"%s"'%name,s))
        if '$SET CASE' in u and name not in units: out.append('none (two readings)'); continue
        if len(hits)>1: out.append('WARNING several programs'); continue
        if not hits: out.append('WARNING several entries' if ent>1 else 'entry' if ent else 'none (no program)'); continue
        body=re.search(r'PROGRAM-ID\. *%s\b(.*?)END PROGRAM'%hits[0],s,re.S|re.I)[1]; me=s[:m.start()].upper().rfind('PROGRAM-ID. %s'%name.upper()); 
        if me>s[:m.start()].upper().rfind('END PROGRAM'): out.append('none (itself: refused before the run)'); continue
        h=re.search(r'(?i)PROCEDURE DIVISION([^.]*)\.',body)[1]; par=[w for w in re.sub(r'(?i)USING|BY|VALUE|REFERENCE|CHAINING|RETURNING +\w+','',h).split()]
        if len(ops)!=len(par): out.append('count'); continue
        if re.search('(?i)RETURNING',h): out.append('RETURNING'); continue
        if re.search('(?i)ANY LENGTH|UNBOUNDED',body): out.append('no size'); continue
        if re.search('(?i)BY VALUE|VALUE',h): out.append('BY VALUE'); continue
        b='A-'+os.path.basename(files[0])[2:-4]
        out.append({'A-ch-comp1x':'kinds','A-ch-obj':'kinds','A-float2text':'kinds','A-text2float':'kinds','A-toptr':'kinds'}.get(b,'none (runs, or by the value)'))
    return ', '.join(out)
for fs in P:
    r=subprocess.run(['nice','-n','4',B,'run','--dialect','MF','--format','FREE',*fs],capture_output=True,text=True); c=json.loads(subprocess.run(['nice','-n','4',B,'check','--json','--for','run,compile','--dialect','MF','--format','FREE',*fs],capture_output=True,text=True).stdout)
    e=[l for l in r.stderr.split('\n') if l and not l.startswith(('What','note','thread'))]
    print(' '.join(os.path.basename(f) for f in fs),'| rule:',model(fs),'| run',r.returncode,re.sub(r'\S*/','',e[0] if e else '')[:200],'| check today',c['exit'],[d['id'] for d in c['diagnostics']])
