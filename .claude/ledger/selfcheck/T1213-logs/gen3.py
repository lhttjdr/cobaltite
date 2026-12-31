import re
L='/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/'
H="       PROGRAM-ID. M.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n"
S="       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n"; O="       OBJECT-COMPUTER. PC.\n"
P="       PROCEDURE DIVISION.\n      D    DISPLAY \"D\"\n           DISPLAY \"1\"\n           STOP RUN.\n"
R='      D    REPLACE =="1"== BY =="2"==.\n'
RM12='RM/COBOL 12 Language Reference, pp. 31, 32: "debugging lines before the OBJECT-COMPUTER paragraph will be compiled only if the D Compile Command Option ... is specified"'
W2='the debugging line in line %d is read as a comment, though REPLACE or COPY REPLACING makes WITH DEBUGGING MODE in its program'
W3='the debugging line in line %d is read as program text, though REPLACE or COPY REPLACING takes WITH DEBUGGING MODE out of its program'
W1='the debugging line in line %d stands before WITH DEBUGGING MODE of its program, and is read as a comment'
W5='the debugging line in line %d is read as program text, though it stands before the OBJECT-COMPUTER paragraph of its program, which comes from a copybook or REPLACE'
B=H+"      DSOURCE-COMPUTER. PC.\n"+S+"       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC 9 VALUE 1.\n      D01 X PIC 9 VALUE 2.\n       PROCEDURE DIVISION.\n           MOVE X TO N\n           DISPLAY N\n           STOP RUN.\n"
# id, dialects, situation, source, text, files, out|None, told|None, check, state, kind of D lines (C/T in order) shall
def c(i,d,sit,src,text,out,kinds,files=(),told=None,check=(),state='ok',pre=True,runs=True): return dict(i=i,d=d,sit=sit,src=src,text=text,out=out,kinds=kinds,files=files,told=told,check=check,state=state,pre=pre,runs=runs)
RUN='MF IBM ISO:1985 RM'
C=[
c(109,'RM','a debugging line before the clause is a comment',RM12,B,'2','CT'),
c(110,'RM','a debugging line with REPLACE between the clause and OBJECT-COMPUTER is a comment',RM12,H+S+R+O+P,'D\n1','CT'),
c(111,'RM','a wrong statement on such a line, in each of two programs of a file; the lines behind OBJECT-COMPUTER are text',RM12,
  H+S+"      DTHIS IS NO COBOL.\n"+O+P+"       END PROGRAM M.\n"+H.replace('M.\n','S.\n',1)+S+"      DNOR IS THIS.\n"+O+P.replace('"1"','"2"')+"       END PROGRAM S.\n",'D\n1','CTCT'),
c(112,'MF IBM ISO:1985 GC','DBL-110: with the clause the line is text there too',"ours: the page allows such lines only behind OBJECT-COMPUTER, and tells of none which is a comment with the clause; HRLHLHPDF203, HRLHLHDEBU01S004 (ED 2.1 en); X3.23-1985, VI-141; Enterprise COBOL 6.5 Language Reference, PDF page 150; GnuCOBOL measured: design/debugging-lines.md, cobc 3.2",H+S+R+O+P,'D\n2','TT'),
c(113,'RM','DBL-110 without OBJECT-COMPUTER: there is no paragraph which the line stands before, so it is text','RM/COBOL 12 Language Reference, pp. 31, 32, 61',H+S+R+P,'D\n2','TT'),
c(114,'RM','OBJECT-COMPUTER itself on a debugging line: it and the line behind it are text','RM/COBOL 12 Language Reference, pp. 31, 32, 61',H+S+"      DOBJECT-COMPUTER. PC.\n"+R+P,'D\n2','TTT'),
c(115,'RM','DBL-114 with the REPLACE before that line, and a comment line between: the REPLACE is a comment',RM12,H+S+R+"      * NOTE\n      DOBJECT-COMPUTER. PC.\n"+P,'D\n1','CTT'),
c(116,'RM','DBL-110 with OBJECT-COMPUTER in a copybook: valid, and not done yet',RM12,H+S+R+"       COPY OBJC.\n"+P,'D\n1','CT',[('OBJC.cpy',O)],[W5%5],['a.cbl:'+W5%5],'defect'),
c(117,'RM','OBJECT-COMPUTER made by REPLACE, and before it a debugging line with COPY of a comment: valid, and not done yet',RM12,"       REPLACE ==XOBJ== BY ==OBJECT-COMPUTER==.\n"+H+S+"      D    COPY NOTES.\n       XOBJ. PC.\n"+P,'D\n1','CT',[('NOTES.cpy','      * A NOTE.\n')],[W5%6],['a.cbl:'+W5%6],'defect'),
c(118,'RM','REPLACE makes the clause; a debugging line before it, and one behind: the second is told. Valid, and not done yet','RM/COBOL 12 Language Reference, pp. 31, 32, 61; ours: as DBL-051',"       REPLACE ==XMODE== BY ==WITH DEBUGGING MODE==.\n"+H+"      DSOURCE-COMPUTER. PC.\n       SOURCE-COMPUTER. PC XMODE.\n"+P,'D\n1','CT',(),[W2%8],['a.cbl:'+W2%8],'defect'),
c(119,'RM','a debugging line before OBJECT-COMPUTER behind a COPY which was not read: a comment in any case, so only the COPY is told',RM12,H+"       COPY CLA.\n      D    REPLACE ==\"1\"== BY ==\"2\"==.\n"+O+"       PROCEDURE DIVISION.\n           DISPLAY \"1\"\n           STOP RUN.\n",None,'C',(),['something is missing here: COPY CLA.'],['!are read as comments'],'refused',False),
c(120,'RM','no OBJECT-COMPUTER; COPY on the debugging line behind the clause, and text behind it: the copybook comes before that text','RM/COBOL 12 Language Reference, p. 61',H+S+"      D    COPY SPEC.\n       PROCEDURE DIVISION.\n      D    DISPLAY AA\n           DISPLAY \"1\"\n           STOP RUN.\n",'A\n1','TT',[('SPEC.cpy',"       SPECIAL-NAMES.\n           SYMBOLIC CHARACTERS AA IS 66.\n")]),
c(121,'RM','OBJECT-COMPUTER in a copybook whose COPY is on a debugging line: that is the paragraph itself, and nothing stands before it','RM/COBOL 12 Language Reference, pp. 31, 32, 61; ours: words which such a COPY brings are on a debugging line (p. 47)',H+S+"      D    COPY OBJC.\n"+P,'D\n1','TT',[('OBJC.cpy',O)]),
c(122,'MF','REPLACE takes the clause away, and the only debugging line is a COPY','ours: as DBL-063',"       REPLACE ==WITH DEBUGGING MODE== BY == ==.\n"+H+S+"       PROCEDURE DIVISION.\n      D    COPY SHOW.\n           DISPLAY \"M\"\n           STOP RUN.\n",None,'C',[('SHOW.cpy','           DISPLAY "C"\n')],[W3%7],['a.cbl:'+W3%7],'refused'),
c(123,'IBM ISO:1985 RM','DBL-122: valid, and not done yet','Enterprise COBOL 6.5 Language Reference, PDF page 150; X3.23-1985, VI-141',"       REPLACE ==WITH DEBUGGING MODE== BY == ==.\n"+H+S+"       PROCEDURE DIVISION.\n      D    COPY SHOW.\n           DISPLAY \"M\"\n           STOP RUN.\n",'M','C',[('SHOW.cpy','           DISPLAY "C"\n')],[W3%7],['a.cbl:'+W3%7],'defect'),
c(124,'ILE FUJITSU ISO:2002','DBL-052 in dialects which are not executed: such lines are only allowed behind the clause','ILE COBOL 7.5 Language Reference, PDF page 102 (after OBJECT-COMPUTER); B1WD-3442-06, PDF page 60 (from OBJECT-COMPUTER on); ISO/IEC FCD 1989:2001, 6.2.7 (after SOURCE-COMPUTER)',B,None,'CT',(),None,['a.cbl:'+W1%4+': put it behind the clause, as such lines are only allowed behind it'],'ok',False,False),
c(125,'ACU TANDEM','DBL-052 where the manual tells no place for such lines: told with that reason','ACUCOBOL-GT Reference Manual 8.1.3, pp. 2-3, 2-5, 4-3; HPE COBOL for TNS/E and TNS/X, PDF pages 40, 102',B,None,'CT',(),None,['a.cbl:'+W1%4+': put it behind the clause, as the manual does not tell what such a line before it is'],'ok',False,False),
]
out=['The programs of the rows DBL-109 to 125, in the format of apps/cobaltite-cli/tests/debugging_lines_cases.txt. `KINDS`: what each debugging line shall be, C a comment and T text; it is no part of the format and goes when they are copied.\n']
for x in C:
    b=[f"=== DBL-{x['i']} {x['sit']} ({x['src']})",f"--- dialects {x['d']}"]
    if x['pre'] : b.append('--- options --preprocess')
    head='--- not' if not x['runs'] else '--- status 0' if x['state']!='refused' else '--- stops'
    b+=[head,x['text'].rstrip('\n')]
    for n,t in x['files']: b+=[f'--- file {n}',t.rstrip('\n')]
    if x['out'] : b+=['--- out',x['out']]
    if x['told']: b+=['--- told']+[t if t.startswith('something') else 'not supported: '+t for t in x['told']]
    b+=['--- check']+list(x['check'])
    b.append(f"KINDS {x['kinds']}")
    out.append('\n'.join(b)+'\n')
import sys
if __name__=='__main__': open(L+'T1213-programs-3.txt','w').write('\n'.join(out))
