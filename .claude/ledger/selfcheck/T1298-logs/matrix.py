import re
from cases import P
from model import told
L='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/'
log=[l.rstrip('\n').split('\t') for l in open('go.log') if l[:3] in('ok ','BAD')]
assert len(log)==len(P)
def today(cell,name,codes):
    rc=int(re.match(name+r' (\d+)',cell)[1]); assert rc in codes,(cell,name)
    return f'looked at, exit {rc}, no FIL003'
out=open(L+'T1298-programs.txt','w'); m=[]
for (row,lab,d,args,src,exp),g in zip(P,log):
    t=told(src,d); src=src.replace('/dev/../home/demo/tmp/T1298-d/esc','/dev/../tmp/a'); lab=lab.replace('/dev/../home/demo/tmp/T1298-d/esc','/dev/../tmp/a')
    out.write(f'=== FILES-{row} {lab}\n--- dialect {d} told {" ".join(map(str,t)) or "none"}\n'+(f'--- level {args[1]} and {args[1].split("=")[0]}=refuse, by [unspecified] of a project\n' if args else '')+'--- source\n'+src+'\n')
    run=g[8].strip(); assert not run.startswith('run 2'),run
    m.append([d,lab,today(g[6],'check',(0,)),today(g[7],'lint',(0,1))+(' at refuse and at unguaranteed, in a project' if args else ''),run[:120],'told at line '+', '.join(map(str,t)) if t else 'silent',f'FILES-{row}'])
hand=[('MF','EXTERNAL file, the WRITEs in two source files','silent (one source)','silent (one source)','as FILES-1201','silent: a limit','none: check and lint look at one source at a time (decision D3); named in the design and the guide'),
('MF','EXTERNAL file, both kinds of WRITE here, RECORDING MODE V in another source','silent','silent','as FILES-1237','told: a false alarm, a limit','none: check and lint look at one source at a time; named in the design and the guide'),
('MF','INDEXED or RELATIVE with ADVANCING','-','-','refused: ADVANCING is not possible for F (files.rs, write)','-','none: format 1 of WRITE is not for them (HRLHLHPDFC0E); compared in FILES-1380'),
('MF','SD','-','-','refused: is only for SORT and MERGE (files.rs, record_of)','-','none: no WRITE names a record of an SD'),
('MF','text, JSON, comments, --rule, copybook','as FIL002 (study)','as FIL002 (study)','-','the forms of FIL002','FML-148'),
('MF','run, compiled and Java of a program which is told','-','-','no remark is printed','no remark is printed','FILES-1379'),
('MF','the remedies in the three ways','-','-','rem.log, disk.log, rule-against-rows.log (run)','the same bytes in each way','FILES-1378'),
('MF','graph and analyze','-','-','-','-','none: they carry only the remarks of source_units::TOLD'),
('MF','description: semantics against ir, each kind of file and a file in a method','-','-','-','equal','FILES-1380')]
with open(L+'T1298-matrix.tsv','w') as f:
    f.write('\t'.join(['dialect and version','ORGANIZATION, directive, ASSIGN, format, name, place or order of the WRITEs (the whole program: T1298-programs.txt)','check today','lint today','run today (before T1217)','check and lint shall','rows'])+'\n')
    for r in m+hand: f.write('\t'.join(r)+'\n')
print(len(m),len(hand))
