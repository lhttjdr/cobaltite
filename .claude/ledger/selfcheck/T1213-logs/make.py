import os,re
exec(open('programs.py').read())
MF='HRLHLHPDF203, HRLHLHDEBU01S002, HRLHLHDEBU01S004 (ED 2.1 en)'; CO='HRLHLHCOMP02 (VC 7.0 en)'
STD='X3.23-1985, VI-10; Enterprise COBOL 6.5 Language Reference, PDF page 150; RM/COBOL 12 Language Reference, p. 61'
MEA='measured: cobc 3.2, tools/gnucobol, design/debugging-lines.md'
five=['MF','IBM','GC','ISO:1985','RM']
W1='the debugging line in line %d stands before WITH DEBUGGING MODE of its program, and is read as a comment'
W2='the debugging line in line %d is read as a comment, though REPLACE or COPY REPLACING makes WITH DEBUGGING MODE in its program'
W3='the debugging line in line %d is read as program text, though REPLACE or COPY REPLACING takes WITH DEBUGGING MODE out of its program'
W4='the debugging line in line %d is read as program text, as the end of the unit WITH DEBUGGING MODE before it was not found'
T1='the debugging lines from line %d on are read as comments: WITH DEBUGGING MODE can be in what was not read before them'
T2='the debugging lines from line %d on are read as comments: whether they are program text depends on the program which copies this file'
T3='the debugging lines from line %d on are read as comments: Hitachi takes them for program text by the option -DebugLine'
FL=':paragraph P1 is never executed'
# id: programs id, dialects, situation, source, out (None: refused), told, check lines, statement lines of the graph
E={}
def e(i,dia,sit,src,out,st,check=(),told=None,prog=None,title2=''): E['%s'%i]=(prog or i[:3],dia,sit,src,out,st,check,told)
e('001',five,'WITH DEBUGGING MODE: an item, a statement and PERFORM on debugging lines',MF+'; '+STD,'P1 3',[10,11,12,13,14,16])
e('002',five,'the same without the clause; also a wrong statement and COPY of a missing copybook on such lines',MF+'; '+STD,'1',[10,15,16,18],['17'+FL])
e('003',five,'an item of a group, and a part of a statement, on a debugging line',MF+'; '+STD,'6YZ',[12,13,15,16])
e('004',five,'one statement over two debugging lines',MF+'; '+STD,'D 1',[9,11,12])
e('005',five,'the name of a paragraph on a debugging line',MF+'; '+STD,'3',[9,10,11,13])
e('006',five,'COPY in column 8 of a debugging line, with the clause',CO+'; '+STD,'2',[10,11,12])
e('007',five,'COPY in column 8 of a debugging line, without the clause: the copybook has an item twice',CO+'; '+STD,'1',[7,8])
e('008',five,'a debugging line in a copybook',CO+'; '+STD,'2',[10,11,12])
e('009',five,'the clause in a copybook',MF+'; X3.23-1985, VI-141','2',[10,11,12])
e('010',['MF','IBM'],'free format: D and a space in column 1','umx1742953017636 (VC 12.0 en)','P1 3',[10,11,12,13,14,16])
e('011',['MF'],'variable format by $SET SOURCEFORMAT','umx1742953017636 (VC 12.0 en)','P1 3',[11,12,13,14,15,17])
e('012',five,'a tab behind the D',MF+'; HRCDRHCDIRCE (VC 11.0 ja)','2',[9,10,11])
e('013',['GC'],'>>D from column 8 on in fixed format','GnuCOBOL 3.2 manual, PDF page 14','D 1',[6,7,8])
e('014',five,'d for D; a debugging line without text',MF+'; '+STD,'D 1',[6,8,9])
e('016',['MF','IBM','ISO:1985'],'two programs, only the first has the clause: the lines of the second are comments',MF+'; '+STD,'D1 2',[6,7,8,16,17])
e('016g',['GC'],'the same with GnuCOBOL: text in both','measured:','D1 D2 2',[6,7,8,15,16,17])
e('017',['MF','IBM','GC','ISO:1985'],'only the second program has the clause',MF+'; '+STD,'D2 2',[7,8,15,16,17])
e('018',['MF','IBM','GC','ISO:1985'],'two contained programs under the clause of the outer one',MF+'; '+STD,'DM DI I DJ J',[6,7,8,9,12,13,14,18,19,20])
e('019',['MF'],'only the first of two contained programs has the clause; lines in all three',MF,'DI I J',[7,8,9,15,16,17,22,23])
e('020',['MF'],'the same, and only that program has a debugging line',MF,'DI I J',[6,7,8,14,15,16,20,21])
e('021',['MF'],'the outer and a contained program have the clause; a program behind them has a wrong debugging line',MF,'DM DI I DJ J',[6,7,8,9,15,16,17,21,22,23,29])
e('022',['MF'],'three levels: the clause in the middle one',MF,'DI DJ',[4,5,11,12,13,16,17])
e('023',['MF','IBM','ISO:1985'],'END PROGRAM in a copybook; the words also in a literal and in a comment',MF+'; '+STD,'END PROGRAM M. D1 2',[6,8,9,10,15,16])
e('024',['MF','IBM','ISO:1985'],'items named CLASS-ID and METHOD-ID in the program with the clause','ours: a name of an item begins no unit; '+MF,'CM 2',[10,11,12,17,18])
e('025',['MF'],'FUNCTION-ID with the clause, and a program behind it',MF,'8',[9,10,11,21,23,24])
e('026',['MF'],'CLASS-ID with the clause: the line of a method is text, that of the program behind is a comment',MF,'2',[12,13,20,21])
e('032',five,'a wrong statement on a debugging line, with the clause: refused as on any other line, and check --for tells it',MF+'; '+STD,None,None,[],'not understood: (')
e('033',['MF','IBM','GC','ISO:1985'],'USE FOR DEBUGGING and a debugging line, without the clause: both are comments','HRLHLHDEBU01S002 (ED 2.1 en)','1',[4,5,9,10,12])
e('039',['MF','IBM'],'DBL-016 with the name of the program as a literal in PROGRAM-ID and END PROGRAM',MF+'; '+STD,'D1 2',[6,7,8,16,17])
e('040',['MF','IBM','ISO:1985'],'DBL-016 with the words and the name in other letters, and the name in the line behind PROGRAM-ID and END PROGRAM',MF+'; '+STD,'D1 2',[7,8,9,18,19])
e('041',['MF'],'a contained program with the name of the outer one, which has the clause, and behind it another one with a debugging line','HRLHLHPDF102 (ED 2.1 en): the end marker of a program inside comes before that of the outer one; '+MF,'DJ J',[6,7,10,14,15,16])
e('046',['MF'],'the same, and a program behind the outer one with a wrong debugging line','HRLHLHPDF102, HRLHLHPDF203 (ED 2.1 en)','DJ J',[6,7,10,14,15,16,22])
e('042',['MF','IBM','ISO:1985'],'DBL-016 without a period behind PROGRAM-ID','ours: the grammar takes it so; '+MF,'D1 2',[6,7,8,16,17])
e('043',['MF'],'DBL-026 with END CLASS without a name','ours: the grammar takes END CLASS without a name; '+MF,'2',[12,13,20,21])
e('047',['MF','IBM','GC','ISO:1985'],'a contained program which ends by END PROGRAM without a name, and behind it another one with a debugging line: the clause goes on','ours: the grammar takes END PROGRAM without a name, which can be that of a contained program; '+MF+'; '+STD,'DJ J',[6,7,10,14,15,16])
NS='not supported: '; MFN='ours: whether it counts no page of Micro Focus tells; HRLHLHDEBU01S002 (ED 2.1 en) has the clause alone'; STDR='Enterprise COBOL 6.5 Language Reference, PDF page 150; X3.23-1985, VI-141'
def ref(i,dia,sit,src,w,prog=None,unc=()): e(i,dia,sit,src,None,None,['a.cbl:'+w,*unc],NS+w,prog)
ref('050',['MF'],'REPLACE makes the clause',MFN,W2%9,None,['11~X is not defined'])
e('051',['IBM','ISO:1985','RM'],'REPLACE makes the clause: valid, and not done yet',STDR,'2',None,['a.cbl:'+W2%9,'11~X is not defined'],NS+W2%9,'050')
ref('052',['MF','IBM','ISO:1985','RM'],'a debugging line before the clause','HRLHLHDEBU01S004 (ED 2.1 en); Enterprise COBOL 6.5 Language Reference, PDF page 150: only after OBJECT-COMPUTER',W1%4,'053')
e('053',['GC'],'a debugging line before the clause is a comment','measured:','2',[11,12,13])
ref('054',['MF','IBM','ISO:1985'],'REPLACE makes END PROGRAM of the program with the clause; the next one has a debugging line','ours: END PROGRAM is looked for before REPLACE; HRLHLHPDF203 (ED 2.1 en)',W4%16)
ref('044',['MF'],'FUNCTION-ID with the clause, whose END FUNCTION REPLACE makes: the message names FUNCTION-ID and END FUNCTION','ours: as DBL-054',W4%23)
ref('045',['MF'],'CLASS-ID with the clause, whose END CLASS REPLACE makes: the message names CLASS-ID and END CLASS','ours: as DBL-054',W4%20)
ref('062',['MF','IBM','ISO:1985','RM'],'REPLACE makes PROGRAM-ID of the program with the clause, so its name is not known; the next one has a debugging line','ours: as DBL-054',W4%13)
ref('063',['MF'],'REPLACE takes the clause away',MFN,W3%7)
e('064',['IBM','ISO:1985','RM'],'REPLACE takes the clause away: valid, and not done yet',STDR,'M',None,['a.cbl:'+W3%7],NS+W3%7,'063')
e('065',['GC'],'REPLACE takes the clause away: the lines are text for cobc','measured:','D M',[7,8,9],prog='063')
ref('066',['MF'],'COPY REPLACING takes the clause away',MFN,W3%6)
e('067',['IBM','ISO:1985','RM'],'COPY REPLACING takes the clause away: valid, and not done yet',STDR,'M',None,['a.cbl:'+W3%6],NS+W3%6,'066')
e('068',['GC'],'COPY REPLACING takes the clause away: text for cobc','measured:','D M',[6,7,8],prog='066')
ref('069',['MF'],'COPY REPLACING makes the clause',MFN,W2%6,'067')
e('085',['IBM','ISO:1985','RM'],'COPY REPLACING makes the clause: valid, and not done yet',STDR,'D M',None,['a.cbl:'+W2%6],NS+W2%6,'067')
e('086',['GC'],'COPY REPLACING makes the clause: comments for cobc','measured:','M',[7,8],prog='067')
e('087',['GC'],'REPLACE makes the clause: comments for cobc','measured:','M',[8,9],prog='068')
e('027',['MF','IBM','ISO:1985','RM'],'two programs without CALL, only the first has the clause; a wrong statement on a debugging line of the second',MF+'; '+STD,'D1 1',[6,7,8,13])
e('028',['RM'],'two programs, only the first has the clause (DBL-016), in check, lint and the graph; run and compiled refuse the CALL (URR042)','RM/COBOL 12 Language Reference, p. 61',None,[6,7,8,16,17],[],'URR042','016')
e('029',['RM'],'contained programs under the clause (DBL-018), in check, lint and the graph; run and compiled refuse the CALL (URR042)','RM/COBOL 12 Language Reference, p. 61',None,[6,7,8,9,12,13,14,18,19,20],[],'URR042','018')
e('030',five,'END PROGRAM in pseudo-text of REPLACE: the clause goes on','ours: words of pseudo-text are no text of the program where they stand; '+MF,'D M',[7,8,9])
e('031',['MF','IBM','ISO:1985'],'PROGRAM-ID and PROGRAM in pseudo-text of COPY REPLACING, a contained program in the copybook, and a program behind with a debugging line','ours: as DBL-030; '+MF,'D I N',[6,7,8,9,15,17,'3','4'])
e('035',['GC'],'the same with GnuCOBOL: text in the last program too','measured:','D I N DN',[6,7,8,9,15,16,17,'3','4'],prog='031')
e('034',['MF'],'USE FOR DEBUGGING without the clause; a contained program has it: its line is text, the section is not performed','HRLHLHDEBU01S002, HRLHLHPDF203 (ED 2.1 en)','1 DI',[4,5,9,10,11,13,19,20])
e('036',five,'WITH DEBUGGING MODE in pseudo-text of a REPLACE behind SOURCE-COMPUTER: no clause','ours: as DBL-030; '+MF,'1',[8,9])
e('037',['MF'],'CLASS-ID with the clause, comment lines before each METHOD-ID: the lines of both methods are text, that of the program behind is a comment',MF,'2',[13,14,19,20,27,28],prog='085')
e('038',['IBM','GC'],'FUNCTION-ID with the clause and a program behind it (DBL-025), in check, lint and the graph; run does not have such functions',STD+'; GnuCOBOL: measured, text in both',None,None,[],'not supported: FU is not a program','025')
e('055',five,'the clause is in a copybook, and copybooks are not read','ours: what was not read is told',None,None,['a.cbl:'+T1%8,'10~X is not defined'],'something is missing here: COPY CLA.')
e('056',five,'the same with --preprocess, and the copybook is missing','ours: what was not read is told',None,None,['a.cbl:'+T1%8,'10~X is not defined'],'something is missing here: COPY CLA.')
e('088',['MF','IBM','GC','ISO:1985'],'the copybook which was not read is of the program around: told for the line of the contained one','ours: what was not read is told',None,None,['a.cbl:'+T1%12,'14~X is not defined'],'something is missing here: COPY CLA.','069')
e('089',['GC'],'the copybook which was not read is of a program before: told, as the clause goes on to the end of the file','ours: what was not read is told',None,None,['a.cbl:'+T1%13,'15~X is not defined'],'something is missing here: COPY CLA.','086')
e('090',['MF','IBM','ISO:1985'],'the same: the clause cannot reach this program, so nothing of it is told, and X is not defined for certain','ours: the clause ends with its program; HRLHLHPDF203 (ED 2.1 en)',None,None,['15:X is not defined','!are read as comments'],'something is missing here: COPY CLA.','086')
e('057',five,'a COPY which was not read in the PROCEDURE DIVISION: nothing of the clause is told','ours: the clause cannot be there',None,None,['!are read as comments'],'something is missing here: COPY CLA.')
e('061',five,'SOURCE-COMPUTER without the clause, and behind it a COPY which was not read: nothing of the clause is told','ours: the clause cannot be there',None,None,['!are read as comments'],'something is missing here: COPY CLA.')
e('058',five,'check of a copybook alone with a debugging line','ours: what was not read is told','n/a',None,['ALONE.cpy:'+T2%3])
e('059',five,'check of a copybook alone without one: nothing is told','ours: nothing is unknown','n/a',None,['!debugging'])
e('060',['HITACHI'],'the program of DBL-001 with Hitachi: comments, and check tells why','3021-3-602-50, PDF page 784','n/a',[10,13,14,16],['a.cbl:'+T3%8])
today={}
for l in open('today.tsv'): c=l.rstrip('\n').split('\t'); today[c[0],c[1]]=c
L='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/'
WT='/home/demo/Workspaces/koopa-rs-t1213-debugging/'
norm=lambda s:' '.join(re.sub(r'\|?-- status 0$|\[0\]$','',s).replace('|',' ').split())
NOTYET=('051','064','067','085'); rows=[]; out=['The programs of design/cases/debugging-lines.tsv with what they shall give, written from the pages (not from an output of Cobaltite).\nFor each: dialects; options; status 0 or stops; the source as a.cbl; further files; out; told by run, compile and java where refused; check: what check and lint\nhave to tell (`17:text` a finding at that line, `10~text` one which is uncertain, `a.cbl:text` a message of preprocessing, `!text` not told; nothing else of kind\nproblem or preprocessing may be there); statements: the lines of all statements of the graph.\n']
def tnow(i,x,k):  # is today right?
    return today.get((i,x),['']*12)[k]
for i,(p,dia,sit,src,o,st,ck,told) in E.items():
    if src=='measured:': src='measured: design/debugging-lines.md, cobc 3.2'
    ds,opts,files=P[p]; ways=[]
    for k in (2,3,4):
        good=[]
        for x in dia:
            t=tnow(p,x,k)
            if t.startswith('n/a') or o=='n/a': good.append('na'); continue
            if k==4 and x=='RM': continue
            ref=('[0]' not in t) if k<4 else 'java refuses' in t
            good.append('ok' if (o is None and ref) or (o is not None and not ref and norm(t)==o) else 'bad')
        ways.append('n/a' if set(good)=={'na'} else 'ok' if all(g=='ok' for g in good) else 'bad')
    g_ok=st is None or all([int(y.split(':')[0]) for y in tnow(p,x,7).split(' WARN')[0].split()]==st or sorted(set(int(y.split(':')[0]) for y in tnow(p,x,7).split(' WARN')[0].split()))==st for x in dia)
    ck_ok=True
    for x in dia:
        t=tnow(p,x,5)
        for c in ck:
            if c[0]=='!': ck_ok&= c[1:] not in t
            else: ck_ok&= re.split('[:~]',c,maxsplit=1)[1][:40] in t
        if not any('~' in c or ':X is' in c for c in ck) and 'problem' in t: ck_ok=False
        if not ck and 'never executed' in t: ck_ok=False
    bad='bad' in ways or not g_ok or not ck_ok
    refused=o is None
    state='defect' if bad or i in NOTYET else 'refused' if refused else 'no-test'
    v=lambda w:'n/a' if w=='n/a' else ('yes' if state=='defect' else 'read')
    if state=='refused': state='no-test'
    exp=(('status 0, shown: '+' / '.join(o.split(' ')) ) if o not in (None,'n/a') and i!='023' else 'status 0, shown: END PROGRAM M. / D1 / 2' if i=='023' else 'refused before the run: '+told if refused else 'nothing is executed')
    if i in NOTYET: exp='status 0, shown: '+' / '.join(o.split(' '))+'; not yet: refused before the run, '+told
    exp+='; check and lint: '+('; '.join(('nothing of "%s"'%c[1:]) if c[0]=='!' else re.sub(r'^a\.cbl:|^ALONE\.cpy:','',c).replace('~',': uncertain, ') for c in ck) or 'nothing')
    if st: st=[int(x) if isinstance(x,int) else x+' of the copybook' for x in st]; exp+='; statements of the graph in lines '+', '.join(map(str,st))
    rid='DBL-'+(i if i!='016g' else '015')
    gcol='n/a' if refused or i in(*NOTYET,'058','059') else v('x')
    if i in('028','029','038','044','045','050','051','052','054','055','056','062','063','064','066','067','069','085','088','089','090'): gcol=v('x')
    rows.append([rid,', '.join(dia).replace('ISO:1985','ISO 1985')+': '+sit,exp,src]+[v(w) for w in ways]+['',state,'',v('x'),gcol])
    out.append('=== %s %s (%s)\n--- dialects %s\n%s--- %s\n%s%s%s--- check\n%s%s'%(rid,sit,src,' '.join(dia),'--- options '+' '.join(opts)+'\n' if opts else '','status 0' if not refused and o!='n/a' else 'stops' if refused else 'not executed',
      ''.join(('' if n==next(iter(files)) and n=='a.cbl' else '--- file %s\n'%n)+t for n,t in files.items()),
      '--- out\n'+('END PROGRAM M.\nD1\n2\n' if i=='023' else ''.join(x+'\n' for x in o.split(' '))) if o not in(None,'n/a') and i not in NOTYET else '',
      '--- told\n%s\n'%told if told else '',''.join(c+'\n' for c in ck),'--- statements %s\n'%' '.join(map(str,st)) if st else ''))
def tool(n,sit,exp,src,r,c,j,state,ck,g): rows.append(['DBL-'+n,sit,exp,src,r,c,j,'',state,'',ck,g])
O='ours: design/debugging-lines.md, Who reads them so'
tool('070','flow, uses and layout of DBL-001, MF','P1 is performed from the start; N is set in lines 10 and 11 and used in 11 and 13, X is used in 10; X has a line in the layout','HRLHLHPDF203 (ED 2.1 en)','n/a','n/a','n/a','defect','yes','n/a')
tool('071','unknown of a program with the clause, with words which the grammar does not know on a debugging line (DBL-032)','the words are among those not understood, as without the D',O,'n/a','n/a','n/a','defect','yes','n/a')
tool('072','parse, query, batch and dialects of DBL-001','the same bytes as before: X, ADD and PERFORM are comments',O,'n/a','n/a','n/a','no-test','read','n/a')
tool('073','format of a program with the clause: a statement before and behind a debugging line which is not laid out','the lines around are laid out, the debugging line stays, and is not joined; also in a project','ours: docs/using/formatter.md, what is not touched','read','n/a','n/a','no-test','n/a','n/a')
tool('074','run --coverage of DBL-001','the statements of lines 11 and 12 are counted, as those of any other line','HRLHLHPDF203 (ED 2.1 en)','read','read','read','no-test','n/a','n/a')
tool('075','the editor (LSP): DBL-001 opened; then the clause taken out in the editor, then written again','no finding; then X is not defined; then none: the same as with the file opened anew',O,'n/a','n/a','n/a','defect','yes','n/a')
tool('076','lint: `*> cobaltite-lint: allow DAT001` behind a statement of a debugging line, with the clause','the finding of that line is not told, and no MET001','ours: docs/using/lint.md','n/a','n/a','n/a','defect','yes','n/a')
tool('077','analyze --base with the manifest of an earlier version, a source with the clause','the unit is written anew','ours: docs/ai/graph-export/units.md, the key has the version','n/a','n/a','n/a','no-test','n/a','read')
tool('078','the programs of CPR-016 to CPR-019 and RPL-018 in check, lint and analyze','no name which is not defined, and the statements which run executes','HRLHLHCOMP02 (VC 7.0 en)','n/a','n/a','n/a','defect','yes','yes')
tool('079','check and lint of OLC-082 with the clause','nothing is told, as OLD is defined','HRLHLHPDF203 (ED 2.1 en)','n/a','n/a','n/a','defect','yes','n/a')
tool('080','check --json --for run,compile,java of DBL-016','nothing is refused, status 0','HRLHLHPDF203 (ED 2.1 en)','n/a','n/a','n/a','defect','yes','n/a')
tool('081','REPLACE and EXEC SQL INCLUDE in column 8 of a debugging line, with the clause and --preprocess, MF','both are done, as in column 12','RM/COBOL 12 Language Reference, p. 61, "as if there were a blank in the indicator area"; HRLHLHCOMP03 (VC 11.0 ja)','yes','yes','yes','defect','yes','yes')
tool('082','EXEC SQL: a line of a statement, and a whole statement, on debugging lines, with the clause and without it; Pro*COBOL','check, lint and the graph have the text which run has: WHERE and COMMIT with the clause, neither without it','no page of Pro*COBOL tells it (8.0.5 to 26); Db2: SC27-8845-02, PDF page 308','read','read','read','unsettled','yes','yes')
tool('083','GnuCOBOL, free format: D and a space in column 1','not yet: text of the program, as cobc 3.2 has no debugging line there without >>D','measured: design/debugging-lines.md, cobc 3.2 with -free','yes','yes','yes','defect','yes','yes')
tool('084','GnuCOBOL: >>D in columns 7 to 9 of fixed format, with the clause','status 0, shown: D / 1; not yet: it is not parsed','measured: design/debugging-lines.md, cobc 3.2','yes','yes','yes','defect','yes','yes')
rows.sort(key=lambda r:r[0])
H='id\tsituation\texpected\tsource\trun\tcompiled\tjava\ttest\tstate\tforms\tcheck\tgraph'
open(WT+'design/cases/debugging-lines.tsv','w').write(H+'\n'+'\n'.join('\t'.join(r) for r in rows)+'\n')
open(L+'T1213-programs.txt','w').write('\n'.join(out))
for r in rows: print(r[0],r[8],r[4:7],r[10:],r[2][:150])
