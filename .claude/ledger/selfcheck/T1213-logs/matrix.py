import re
rows=[l.split('\t') for l in open('/home/demo/Workspaces/koopa-rs-t1213-debugging/design/cases/debugging-lines.tsv').read().split('\n')[1:] if l]
ids={r[0] for r in rows}
T={}
for l in open('today.tsv'): c=l.rstrip('\n').split('\t'); T[c[0],c[1]]=c
out=['dialect\tclause and program\tformat\tkind of line\tway\ttoday (tried with the program of the row)\tshall\trows']
WAY=[('run',2),('compiled',3),('Java',4),('check',5),('lint',6),('graph',7)]
def rid(p,d): return 'DBL-015' if p=='016' and d=='GC' else {('050','IBM'):'DBL-051',('050','ISO:1985'):'DBL-051',('050','RM'):'DBL-051',('053','MF'):'DBL-052',('053','IBM'):'DBL-052',('053','ISO:1985'):'DBL-052',('053','RM'):'DBL-052'}.get((p,d),'DBL-'+p)
REL=[('own clause','001'),('no clause','002'),('contained under the outer clause','018'),('clause of a contained program only, line in the outer one and in its sibling','019'),('the same, line only in the contained one','020'),('clause of both; program behind them','021'),('three levels, clause in the middle','022'),('program behind one with the clause','016'),('program before one with the clause','017'),('END PROGRAM in a copybook','023'),('items named as a unit','024'),('FUNCTION-ID','025'),('CLASS-ID, METHOD-ID','026'),('clause in a copybook which is read','009'),('clause in a copybook, not read','055'),('clause in a copybook, missing','056'),('clause by REPLACE','050'),('line before the clause','053'),('END PROGRAM by REPLACE','054'),('USE FOR DEBUGGING, no clause','033')]
KIND=[('item','001'),('part of a statement, item of a group','003'),('whole statement over lines','004'),('paragraph name','005'),('COPY, clause','006'),('COPY, no clause','007'),('line in a copybook','008'),('d, line without text','014'),('wrong statement, clause','032')]
FORM=[('free','010'),('variable','011'),('tab','012'),('>>D from column 8','013')]
NONE={('019'):{'IBM':'the configuration section only in the outermost program (4.2 LR, PDF page 137)','GC':'cobc 3.2: CONFIGURATION SECTION not allowed in nested programs','ISO:1985':'a contained program has no Configuration Section (X3.23-1985)','RM':'as ISO 1985'}}
for x in('020','021','022'): NONE[x]=NONE['019']
def why(p,d):
    if p in NONE and d in NONE[p]: return NONE[p][d]
    if d=='RM' and p in('016','017','018','023','024','054'): return 'run refuses each CALL with the rules of RM (URR042); the reach is DBL-016 by another dialect, and the unit test of the stage has RM'
    if p in('025','026'): return 'no FUNCTION-ID or CLASS-ID which is executed in this dialect'
    if p=='024': return 'cobc 3.2: CLASS-ID is a reserved word'
    if p=='010': return 'DBL-083' if d=='GC' else 'IBM and ISO 1985 have no free format; the stage does not ask the format' 
    if p=='011': return '$SET SOURCEFORMAT is of Micro Focus'
    if p=='012': return 'DBL-012 with MF, IBM and GC: tabs are replaced before the stage'
    if p=='013': return '>>D is of GnuCOBOL and ISO 2002 here; DBL-084 for the indicator area' 
    if p=='033': return 'DBL-033 with MF, IBM, GC: the lowering skips the section, not this rule'
    if p=='056': return 'DBL-056 with MF, IBM: the same code for all'
    if p=='054' and d=='GC': return 'for GnuCOBOL the clause goes on to the end of the file: text is right (cobc 3.2 the same)'
    if p=='023': return 'the clause goes on to the end of the file, END PROGRAM is not asked (cobc 3.2 the same: D1, D2)'
    if p=='050': return 'W1 by the code of DBL-053; cobc 3.2 takes the lines for comments'
    if p=='026': return 'classes are of Micro Focus'
    return 'not executed'
def shall(p,d):
    r=next((r for r in rows if r[0]==rid(p,d)),None); return r[2] if r else ''
for d in['MF','IBM','GC','ISO:1985','RM']:
    for name,p,f,k in [(n,p,'fixed','whole statement') for n,p in REL]+[('own clause' if 'no clause' not in n else 'no clause',p,'fixed',n) for n,p in KIND]+[('own clause',p,n,'item, statements') for n,p in FORM]:
        r=next((r for r in rows if r[0]==rid(p,d)),None); has=(p,d) in T and r is not None and d.replace(':',' ') in r[1].split(': ')[0].split(', ')
        for w,i in WAY:
            if not has: out.append('\t'.join([d,name,f,k,w,T[p,d][i][:150] if (p,d) in T else 'not such a program','','none: '+why(p,d)])); continue
            if w=='Java' and d=='RM': out.append('\t'.join([d,name,f,k,w,T[p,d][i][:150],'','none: Java has no rules of RM/COBOL'])); continue
            out.append('\t'.join([d,name,f,k,w,T[p,d][i][:220],shall(p,d)[:260],rid(p,d)]))
for d,w,t,s,r in [('all','coverage','lines 11 and 12 counted (tried, MF)','the same','DBL-074'),('all','LSP and desktop','read: session::options, as the graph','by the clause','DBL-075'),('all','format','the line stays (tried, MF, with and without a project setting)','the same','DBL-073'),('all','parse, query, batch, dialects','comments (query tried)','the same bytes','DBL-072'),('all','detect','read: a parser of its own without a dialect','the same','DBL-072'),('all','unknown','0 words not understood (tried)','the words of the line count','DBL-071'),('all','flow, uses, layout','X and P1 missing (tried)','there','DBL-070'),('all','analyze --base','read: the key has the version and the hash of the program','written anew','DBL-077'),('all','lint, allow comment on the line','MET001 beside it (tried)','works','DBL-076'),('MF','check --for run,compile,java','refused 1 for each (tried, DBL-016)','0','DBL-080'),('MF','check, lint of OLC-082','OLD is not defined','nothing','DBL-079'),('MF','check, lint, graph of CPR-016 to 019, RPL-018','check and lint silent (tried); the graph lacks the statements, as with DBL-006','as run','DBL-078'),('MF','REPLACE, EXEC SQL INCLUDE in column 8','refused, or not done (tried)','done','DBL-081'),('Pro*COBOL','EXEC SQL on and with such lines','graph and lint lack them, ir has them (tried)','the same in all','DBL-082'),('all','a copybook checked alone, with and without a line','nothing told (tried)','told','DBL-058, DBL-059'),('MF','a COPY not read in the PROCEDURE DIVISION','the COPY alone is told (tried)','the same','DBL-057'),('MF','a COPY not read behind a SOURCE-COMPUTER without the clause','the COPY alone is told (tried)','the same','DBL-061'),('HITACHI','check, lint, graph','X is not defined (tried)','comments, and told why','DBL-060'),('HITACHI','run, compiled, Java','refused: no rules (tried)','the same','none: Hitachi programs are not executed'),('FUJITSU, ACU, ILE, TANDEM, ISO:2002 and later','check','X is not defined (tried)','as ISO 1985','DBL-001 by the same code; the unit test of debugging_reach has every dialect'),('the same','run','refused: no rules (tried)','the same','none: not executed')]:
    out.append('\t'.join([d,'own clause','fixed','item, statement',w,t,s,r]))
open('/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1213-matrix.tsv','w').write('\n'.join(re.sub(r' \[0\]','',l) for l in out)+'\n')
used=set(re.findall(r'DBL-\d+','\n'.join(out))); print(len(out)-1,'cells; rows without a cell:',sorted(ids-used),'; unknown ids',sorted(used-ids)); print(sum('none: not executed' in o for o in out),[o.split('\t')[:4] for o in out if o.endswith('none: not executed')][:8])
