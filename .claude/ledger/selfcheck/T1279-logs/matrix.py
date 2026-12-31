out=[['how the run ends','where','first program','platform of the rules','way','status today','status by the rule','rows']]
ways=['run','compiled','Java','run --json']
today={'run':'3','compiled':'3','Java':'3','run --json':'3'}
def add(*a): out.append(list(a))
err=[('error 163','EXS-001, EXS-014','EXS-002','EXS-003','EXS-004'),('text holds a path or data with words of ours','EXS-007, EXS-054, EXS-055','EXS-002','EXS-003','EXS-004'),('in EXEC SQL: missing parameter','EXS-062','EXS-002','EXS-003','EXS-004'),('division by zero, CHECKDIV OSVS and the like','EXS-068','EXS-002','EXS-003','EXS-004'),('beyond the argument','EXS-070','EXS-002','EXS-003','EXS-004'),('file error 43, 38, 9/007','EXS-071','EXS-002','EXS-003','EXS-004'),('missing program','EXS-005','EXS-002','EXS-003','EXS-004'),('subscript','EXS-008','EXS-002','EXS-003','EXS-004'),('OPEN without FILE STATUS','EXS-009','EXS-002','EXS-003','EXS-004'),('parameter not given','EXS-011','EXS-002','EXS-003','EXS-004'),('PERFORM not come back, 154','EXS-012','EXS-002','EXS-003','EXS-004'),('too many calls','EXS-013','EXS-002','EXS-003','EXS-004')]
for e,u,w,n,o in err:
  for way in ways:
    j=', EXS-044' if 'json' in way else ''
    for first,plat,st,row in (('MF','unix','255',u),('MF','windows','32',w),('MF','none','255 or 32 by the host',n),('IBM, GC, RM, HI','any','3',o)):
      add(e,'during the run',first,plat,way,'3',st,row+j)
for e,row,ja in (('not supported','EXS-018, EXS-019',1),('not yet:','EXS-020',1),('named point','EXS-021',1),('undefined, not known','EXS-022, EXS-023, EXS-025',1),('in Cobaltite','EXS-024',1),('description lacks it','EXS-026, EXS-027',1),('limit of ours (COBALTITE_PIPE_WAIT, digits)','EXS-048, EXS-056',1),('point in a place without a head','EXS-064',1),('stops in EXEC SQL','EXS-063',1),('class which is not executed','EXS-066',1),('internal error','EXS-051',1)):
  for way in ways: add(e,'during the run','any','any',way,'3','3',row+(', EXS-045' if 'json' in way else ''))
for e,row,c,j in (('EXEC SQL without a description','EXS-028','3','3'),('EXEC CICS, DLI without a description','EXS-029','3',None),('CD without a system','EXS-030','3',None),('UCA041','EXS-031',None,'3'),('RETURNING or ANY LENGTH of the first program','EXS-032',None,None),('configuration files','EXS-033','3','3')):
  for way in ways:
    v={'compiled':c,'Java':j}.get(way,'3')
    add(e,'before the first program','any','any',way,v or 'refused when it is made',v or 'as today',row if v else 'none: '+('compile' if way=='compiled' else 'cobaltite java')+' refuses the program, status 1, so nothing runs (today.log, today3.log, trial of the study)')
for e,mf,ibm in (('output lost in the middle','EXS-037','EXS-040'),('output lost at the end','EXS-038','EXS-040')):
  for way in ways:
    if 'json' in way: add(e,'DISPLAY','any','any',way,'-','-','none: with --json what is shown goes into the document and not to a device'); continue
    t='3' if way!='Java' else '0 or RETURN-CODE'
    add(e,'DISPLAY','MF','any',way,t,'255 or 32',mf if way!='Java' else 'EXS-039'); add(e,'DISPLAY','others','any',way,t,'3',ibm if way!='Java' else 'EXS-039')
for way in ways:
  add('file left open cannot be written','end of the run, CANCEL','MF','any',way,'3','255 or 32','EXS-041'+(', EXS-046' if 'json' in way else ''))
  add('pipe left open, UFI020','end of the run, CANCEL','MF','any',way,'3','3','EXS-042')
  add('pipe left open after an error','end of the run','MF','any',way,'3','255 or 32','EXS-043')
  add('error in a program of another dialect','called program','MF calls IBM','any',way,'3','255 or 32','EXS-034')
  add('error in a program of another dialect','called program','IBM calls MF','any',way,'3','3','EXS-035')
  add('error in a program which CHAIN starts','new main program','MF','any',way,'3','255 or 32','EXS-036' if way!='Java' else 'none: Java refuses CHAIN, not yet (calls-1826)')
  add('no error: handled by the program','ON EXCEPTION, SIZE ERROR, FILE STATUS','any','any',way,'0','0','EXS-006, EXS-010, EXS-017')
  add('no error: STOP RUN GIVING 3, RETURN-CODE -1','end','MF','any',way,'3; 255','the same','EXS-015, EXS-016')
for way in ('interpreter','--compiled','--java'): add('test case with an error','cobaltite test','MF','any',way,'1, a document','the same','EXS-047')
add('error in a run which only analyses','cobaltite sql','MF','any','run','3','3','EXS-049')
add('error with --coverage','run','MF','any','run','3','255 or 32','EXS-050')
add('error with --coverage','agent of the program','MF','any','compiled','3','255 or 32','EXS-050')
for w in ('check','lint','graph'): add('any','-','any','any',w,'-','-','none: they execute nothing; no ExitCode is set for a run in cobaltite-graph, -lint, -semantics (study, section 3)')
add('key or signal','the system ends the process','any','any','all','130, 143','the same','none: the system gives the status, not Cobaltite (design/exit-status.md, section 5)')
for way in ways:
  add('STOP RUN GIVING 5, a file cannot be closed','end of the run','MF','any',way,'3','255 or 32','EXS-059'); add('STOP RUN GIVING 5, pipe left open','end of the run','MF','any',way,'3','3','EXS-060')
  add('CHAIN to a program of another dialect','new main program','MF, IBM','any',way,'3','by the first: 255, 3','EXS-061' if way!='Java' else 'none: Java refuses CHAIN, not yet (calls-1826)')
  add('RETURN-CODE -1 on Linux','end','MF','windows',way,'255','255','EXS-058')
add('exception of the JVM','during the run','any','any','Java','3','3','EXS-057')
for way in ways: add('call of an active program','during the run','MF','any',way,'3','255 or 32','EXS-069' if way!='Java' else 'none: Java refuses the program when it is translated (today-fatal.log)')
for way in ('run','compiled'): add('output lost at CANCEL or ACCEPT','a flush before a statement','MF','any',way,'3','255 or 32','EXS-072')
add('a new error number without the constructor','the sources','-','-','Rust and Java','not told','a red test','EXS-065')
for way in ways: add('run-time error without the constructor','during the run','MF','any',way,'3','3, not yet','EXS-067')
for way in ways: add('part of an item out of it','during the run','MF','any',way,'3','255 or 32','EXS-067')
add('item not known in a test case','cobaltite test','MF','any','all','1, a document','the same','EXS-053')
print('\n'.join('\t'.join(r) for r in out))
