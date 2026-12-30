import os,re
exec(open('programs.py').read())
MF='HRLHLHPDF203, HRLHLHDEBU01S002, HRLHLHDEBU01S004 (ED 2.1 en)'; CO='HRLHLHCOMP02 (VC 7.0 en)'
STD='X3.23-1985, VI-10; Enterprise COBOL 6.5 Language Reference, PDF page 150; RM/COBOL 12 Language Reference, p. 61'
MEA='measured: cobc 3.2, tools/gnucobol, design/debugging-lines.md'
five=['MF','IBM','GC','ISO:1985','RM']
W1='the debugging line in line %d is read as a comment, though its program is WITH DEBUGGING MODE'
W2='the debugging line in line %d is read as program text, though its program is not WITH DEBUGGING MODE'
W3='the debugging lines from line %d on are read as comments: WITH DEBUGGING MODE can be in what was not read before them'
W4='the debugging lines from line %d on are read as comments: whether they are program text depends on the program which copies this file'
W5='the debugging lines from line %d on are read as comments: Hitachi takes them for program text by the option -DebugLine'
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
e('010',['MF'],'free format: D and a space in column 1','umx1742953017636 (VC 12.0 en)','P1 3',[10,11,12,13,14,16])
e('011',['MF'],'variable format by $SET SOURCEFORMAT','umx1742953017636 (VC 12.0 en)','P1 3',[11,12,13,14,15,17])
e('012',['MF','IBM','GC'],'a tab behind the D',MF+'; HRCDRHCDIRCE (VC 11.0 ja)','2',[9,10,11])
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
e('033',['MF','IBM','GC'],'USE FOR DEBUGGING and a debugging line, without the clause: both are comments','HRLHLHDEBU01S002 (ED 2.1 en)','1',[4,5,9,10,12])
e('050',['MF'],'REPLACE makes the clause','ours: whether it counts no page of Micro Focus tells; HRLHLHDEBU01S002 (ED 2.1 en) has the clause alone',None,None,['a.cbl:'+W1%9,'11~X is not defined'],'not supported: '+W1%9)
e('051',['IBM','ISO:1985','RM'],'REPLACE makes the clause: valid, and refused','Enterprise COBOL 6.5 Language Reference, PDF page 150; X3.23-1985, VI-141','2',None,['a.cbl:'+W1%9,'11~X is not defined'],'not supported: '+W1%9,'050')
e('052',['MF','IBM','ISO:1985','RM'],'a debugging line before the clause','HRLHLHDEBU01S004 (ED 2.1 en); Enterprise COBOL 6.5 Language Reference, PDF page 150: only after OBJECT-COMPUTER',None,None,['a.cbl:'+W1%4],'not supported: '+W1%4,'053')
e('053',['GC'],'a debugging line before the clause: a comment for cobc','measured:','2',None,['a.cbl:'+W1%4],'not supported: '+W1%4,'053')
e('054',['MF','IBM','ISO:1985'],'REPLACE makes END PROGRAM of the program with the clause; the next one has a debugging line','ours: END PROGRAM is looked for before REPLACE; HRLHLHPDF203 (ED 2.1 en)',None,None,['a.cbl:'+W2%16],'not supported: '+W2%16)
e('055',five,'the clause is in a copybook, and copybooks are not read','ours: what was not read is told',None,None,['a.cbl:'+W3%8,'10~X is not defined'],'something is missing here: COPY CLA.')
e('056',['MF','IBM'],'the same with --preprocess, and the copybook is missing','ours: what was not read is told',None,None,['a.cbl:'+W3%8,'10~X is not defined'],'something is missing here: COPY CLA.')
e('057',['MF'],'a COPY which was not read in the PROCEDURE DIVISION: nothing of the clause is told','ours: the clause cannot be there',None,None,['!are read as comments'],'something is missing here: COPY CLA.')
e('061',['MF'],'SOURCE-COMPUTER without the clause, and behind it a COPY which was not read: nothing of the clause is told','ours: the clause cannot be there',None,None,['!are read as comments'],'something is missing here: COPY CLA.')
e('058',['MF','IBM','GC'],'check of a copybook alone with a debugging line','ours: what was not read is told','n/a',None,['ALONE.cpy:'+W4%3])
e('059',['MF'],'check of a copybook alone without one: nothing is told','ours: nothing is unknown','n/a',None,['!debugging'])
e('060',['HITACHI'],'the program of DBL-001 with Hitachi: comments, and check tells why','3021-3-602-50, PDF page 784','n/a',[10,13,14,16],['a.cbl:'+W5%8])
today={}
for l in open('today.tsv'): c=l.rstrip('\n').split('\t'); today[c[0],c[1]]=c
L='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/'
WT='/home/demo/Workspaces/koopa-rs-t1213-debugging/'
norm=lambda s:' '.join(re.sub(r'\|?-- status 0$|\[0\]$','',s).replace('|',' ').split())
rows=[]; out=['The programs of design/cases/debugging-lines.tsv with what they shall give, written from the pages (not from an output of Cobaltite).\nFor each: dialects; options; status 0 or stops; the source as a.cbl; further files; out; told by run, compile and java where refused; check: what check and lint\nhave to tell (`17:text` a finding at that line, `10~text` one which is uncertain, `a.cbl:text` a message of preprocessing, `!text` not told; nothing else of kind\nproblem or preprocessing may be there); statements: the lines of all statements of the graph.\n']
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
    state='defect' if bad or i in('051','053') else 'refused' if refused else 'no-test'
    v=lambda w:'n/a' if w=='n/a' else ('yes' if state=='defect' else 'read')
    if state=='refused': state='no-test'
    exp=(('status 0, shown: '+' / '.join(o.split(' ')) ) if o not in (None,'n/a') and i!='023' else 'status 0, shown: END PROGRAM M. / D1 / 2' if i=='023' else 'refused before the run: '+told if refused else 'nothing is executed')
    if i in('051','053'): exp='status 0, shown: 2; not yet: refused before the run, '+told
    exp+='; check and lint: '+('; '.join(('nothing of "%s"'%c[1:]) if c[0]=='!' else re.sub(r'^a\.cbl:|^ALONE\.cpy:','',c).replace('~',': uncertain, ') for c in ck) or 'nothing')
    if st: exp+='; statements of the graph in lines '+', '.join(map(str,st))
    rid='DBL-'+(i if i!='016g' else '015')
    gcol='n/a' if refused or i in('051','053','058','059') else v('x')
    if i in('050','051','052','053','054','055','056'): gcol=v('x')
    rows.append([rid,', '.join(dia).replace('ISO:1985','ISO 1985')+': '+sit,exp,src]+[v(w) for w in ways]+['',state,'',v('x'),gcol])
    out.append('=== %s %s (%s)\n--- dialects %s\n%s--- %s\n%s%s%s--- check\n%s%s'%(rid,sit,src,' '.join(dia),'--- options '+' '.join(opts)+'\n' if opts else '','status 0' if not refused and o!='n/a' else 'stops' if refused else 'not executed',
      ''.join(('' if n==next(iter(files)) and n=='a.cbl' else '--- file %s\n'%n)+t for n,t in files.items()),
      '--- out\n'+('END PROGRAM M.\nD1\n2\n' if i=='023' else ''.join(x+'\n' for x in o.split(' '))) if o not in(None,'n/a') and i not in('051','053') else '',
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
