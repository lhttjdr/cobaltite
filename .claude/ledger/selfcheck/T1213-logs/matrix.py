import re
rows=[l.split('\t') for l in open('/home/demo/Workspaces/koopa-rs-t1213-debugging/design/cases/debugging-lines.tsv').read().split('\n')[1:] if l]
ids={r[0] for r in rows}
T={}
for l in open('today.tsv'): c=l.rstrip('\n').split('\t'); T[c[0],c[1]]=c
out=['dialect\tclause and program\tformat\tkind of line\tway\ttoday (tried with the program of the row)\tshall\trows']
WAY=[('run',2),('compiled',3),('Java',4),('check',5),('lint',6),('graph',7)]
MAP={'016':{'GC':'015','RM':'028'},'018':{'RM':'029'},'031':{'GC':'035'},'025':{'IBM':'038','GC':'038'},'050':{x:'051' for x in('IBM','ISO:1985','RM')},'053':{x:'052' for x in('MF','IBM','ISO:1985','RM')},'063':{'GC':'065',**{x:'064' for x in('IBM','ISO:1985','RM')}},'066':{'GC':'068',**{x:'067' for x in('IBM','ISO:1985','RM')}},'067':{'MF':'069','GC':'086',**{x:'085' for x in('IBM','ISO:1985','RM')}},'068':{'GC':'087'},'069':{x:'088' for x in('MF','IBM','GC','ISO:1985')},'086':{'GC':'089',**{x:'090' for x in('MF','IBM','ISO:1985')}},'085':{'MF':'037'}}
def rid(p,d): return 'DBL-'+MAP.get(p,{}).get(d,p)
REL=[('own clause','001'),('no clause','002'),('contained under the outer clause','018'),('clause of a contained program only, line in the outer one and in its sibling','019'),('the same, line only in the contained one','020'),('clause of both; program behind them','021'),('three levels, clause in the middle','022'),('program behind one with the clause','016'),('program before one with the clause','017'),('END PROGRAM in a copybook','023'),('items named as a unit','024'),('FUNCTION-ID','025'),('CLASS-ID, METHOD-ID','026'),('clause in a copybook which is read','009'),('clause in a copybook, not read','055'),('clause in a copybook, missing','056'),('clause by REPLACE','050'),('line before the clause','053'),('END PROGRAM by REPLACE','054'),('USE FOR DEBUGGING, no clause','033'),('USE FOR DEBUGGING, clause of the contained program','034'),('program behind, wrong statement on its line','027'),('END PROGRAM in pseudo-text of REPLACE','030'),('PROGRAM-ID in pseudo-text of COPY REPLACING','031'),('the clause in pseudo-text behind SOURCE-COMPUTER','036'),('clause by REPLACE, no undefined name','068'),('clause taken away by REPLACE','063'),('clause taken away by COPY REPLACING','066'),('clause by COPY REPLACING','067'),('PROGRAM-ID by REPLACE','062'),('unread copybook of the outer program','069'),('unread copybook of the program before','086'),('comment lines before METHOD-ID','085'),('name as a literal','039'),('words and name in other letters and lines','040'),('contained program of the same name','041'),('the same, and a program behind','046'),('PROGRAM-ID without a period','042'),('contained program ended without a name','047'),('END CLASS without a name','043'),('END FUNCTION by REPLACE','044'),('END CLASS by REPLACE','045'),('unread COPY in the PROCEDURE DIVISION','057'),('unread COPY behind a complete SOURCE-COMPUTER','061'),('copybook alone','058')]
KIND=[('item','001'),('part of a statement, item of a group','003'),('whole statement over lines','004'),('paragraph name','005'),('COPY, clause','006'),('COPY, no clause','007'),('line in a copybook','008'),('d, line without text','014'),('wrong statement, clause','032')]
FORM=[('free','010'),('variable','011'),('tab','012'),('>>D from column 8','013')]
NONE={('019'):{'IBM':'the configuration section only in the outermost program (4.2 LR, PDF page 137)','GC':'cobc 3.2: CONFIGURATION SECTION not allowed in nested programs','ISO:1985':'a contained program has no Configuration Section (X3.23-1985)','RM':'as ISO 1985'}}
for x in('020','021','022'): NONE[x]=NONE['019']
def why(p,d):
    if p in NONE and d in NONE[p]: return 'not a valid program, in any way: '+NONE[p][d]
    if p in('026','085'): return 'not a valid program, in any way: '+{'IBM':'the configuration section of a class has only REPOSITORY (4.2 LR, PDF page 137)','GC':'cobc 3.2 has no classes','ISO:1985':'no classes in the standard of 1985','RM':'no classes in RM/COBOL'}.get(d,'')
    if p=='025': return 'not a valid program, in any way: no FUNCTION-ID in '+('the standard of 1985' if d!='RM' else 'RM/COBOL')
    if p=='024' and d=='GC': return 'not a valid program: cobc 3.2, CLASS-ID is a reserved word'
    if p in('017','023','024','031') and d=='RM': return 'DBL-028 and 029 for check, lint and the graph: the stage and its reach are the same for all forms; run and compiled refuse the CALL (URR042)'
    if p=='010': return {'GC':'DBL-083','ISO:1985':'not a valid program, in any way: no free format in the standard of 1985','RM':'not a valid program, in any way: no free format in RM/COBOL'}[d]
    if p=='011': return 'not a valid program, in any way: $SET SOURCEFORMAT is of Micro Focus'
    if p=='013': return {'MF':'DBL-001: >>D is no form of the pages of Micro Focus','IBM':'>>D is no form of the pages of IBM read','ISO:1985':'>>D is of the standard of 2002','RM':'>>D is no form of RM/COBOL'}[d]
    if p in('033','034'): return 'USE FOR DEBUGGING has no rules for RM/COBOL: refused by run; check, lint and the graph as DBL-033' if d=='RM' else 'the configuration section only in the outermost program, as DBL-019'
    if p=='023' and d=='GC': return 'the end is not asked, cobc 3.2 shows both lines: DBL-015'
    if p=='027' and d=='GC': return 'text for cobc, and refused as DBL-032'
    if p=='030': return ''
    if p=='054': return 'the clause goes on to the end of the file (cobc 3.2 the same): DBL-015' if d=='GC' else 'DBL-062, by the same words'
    if p=='062': return 'as DBL-015: END PROGRAM is not asked'
    if p=='068': return 'DBL-050, 051: the same without an undefined name'
    if p=='050': return 'DBL-087, where cobc makes a program'
    if p in('069','086') and d=='RM': return 'DBL-088, 090: run and compiled refuse the CALL too, and check, lint and the graph read alike'
    if p in('043','044','045'): return {'043':'classes and','044':'user functions and','045':'classes and'}[p]+' their end: '+('GnuCOBOL does not ask the end, DBL-015' if d=='GC' else 'the same code as the row for Micro Focus; not executed, and for check, lint and the graph DBL-038 and 026')
    if p in('041','046'): return 'the end is not asked: DBL-015' if d=='GC' else 'the names of programs in one another have to differ there; the same code'
    if p=='047': return 'DBL-029 for RM/COBOL: run and compiled refuse the CALL (URR042)'
    if p=='042': return 'the end is not asked: DBL-015' if d=='GC' else 'DBL-028 for RM/COBOL, the same code'
    if p=='039': return 'a literal there is an extension: '+d+' has none' if d!='GC' else 'the end is not asked: DBL-015'
    if p=='040': return 'the end is not asked: DBL-015' if d=='GC' else 'DBL-028 for RM/COBOL'
    return 'not such a program'
def shall(p,d):
    r=next((r for r in rows if r[0]==rid(p,d)),None); return r[2] if r else ''
for d in['MF','IBM','GC','ISO:1985','RM']:
    for name,p,f,k in [(n,p,'fixed','whole statement') for n,p in REL]+[('own clause' if 'no clause' not in n else 'no clause',p,'fixed',n) for n,p in KIND]+[('own clause',p,n,'item, statements') for n,p in FORM]:
        r=next((r for r in rows if r[0]==rid(p,d)),None); has=(p,d) in T and r is not None and d.replace(':',' ') in r[1].split(': ')[0].split(', ')
        for w,i in WAY:
            if not has: out.append('\t'.join([d,name,f,k,w,T[p,d][i][:150] if (p,d) in T else 'not such a program','','none: '+why(p,d)])); continue
            if w=='Java' and d=='RM': out.append('\t'.join([d,name,f,k,w,T[p,d][i][:150],'','none: Java has no rules of RM/COBOL'])); continue
            out.append('\t'.join([d,name,f,k,w,T[p,d][i][:220],shall(p,d)[:260],rid(p,d)]))
for d,w,t,s,r in [('all','coverage','lines 11 and 12 counted (tried, MF)','the same','DBL-074'),('all','LSP and desktop','read: session::options, as the graph','by the clause','DBL-075'),('all','format','the line stays (tried, MF, with and without a project setting)','the same','DBL-073'),('all','parse, query, batch, dialects','comments (query tried)','the same bytes','DBL-072'),('all','detect','read: a parser of its own without a dialect','the same','DBL-072'),('all','unknown','0 words not understood (tried)','the words of the line count','DBL-071'),('all','flow, uses, layout','X and P1 missing (tried)','there','DBL-070'),('all','analyze --base','read: the key has the version and the hash of the program','written anew','DBL-077'),('all','lint, allow comment on the line','MET001 beside it (tried)','works','DBL-076'),('MF','check --for run,compile,java','refused 1 for each (tried, DBL-016)','0','DBL-080'),('MF','check, lint of OLC-082','OLD is not defined','nothing','DBL-079'),('MF','check, lint, graph of CPR-016 to 019, RPL-018','check and lint silent (tried); the graph lacks the statements, as with DBL-006','as run','DBL-078'),('MF','REPLACE, EXEC SQL INCLUDE in column 8','refused, or not done (tried)','done','DBL-081'),('Pro*COBOL','EXEC SQL on and with such lines','graph and lint lack them, ir has them (tried)','the same in all','DBL-082'),('GC','>>D in columns 7 to 9 of fixed format','not parsed (tried)','not yet','DBL-084'),('all','a copybook checked alone, with and without a line','nothing told (tried)','told','DBL-058, DBL-059'),('MF','a COPY not read in the PROCEDURE DIVISION','the COPY alone is told (tried)','the same','DBL-057'),('MF','a COPY not read behind a SOURCE-COMPUTER without the clause','the COPY alone is told (tried)','the same','DBL-061'),('HITACHI','check, lint, graph','X is not defined (tried)','comments, and told why','DBL-060'),('HITACHI','run, compiled, Java','refused: no rules (tried)','the same','none: Hitachi programs are not executed'),('FUJITSU, ACU, ILE, TANDEM, ISO:2002 and later','check','X is not defined (tried)','as ISO 1985','DBL-001 by the same code; the unit test of debugging_reach has every dialect'),('the same','run','refused: no rules (tried)','the same','none: not executed')]:
    out.append('\t'.join([d,'own clause','fixed','item, statement',w,t,s,r]))
open('/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1213-matrix.tsv','w').write('\n'.join(re.sub(r' \[0\]','',l) for l in out)+'\n')
used=set(re.findall(r'DBL-\d+','\n'.join(out))); print(len(out)-1,'cells; rows without a cell:',sorted(ids-used),'; unknown ids',sorted(used-ids)); print(sum('none: not executed' in o for o in out),[o.split('\t')[:4] for o in out if o.endswith('none: not executed')][:8])
