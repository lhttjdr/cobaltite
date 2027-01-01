# sweep.py: ways in which two names are one storage x statements which ask; the same statement with one name for both is the reference
import os,json,re
D=os.path.expanduser('~/.cobaltite/scratch-moved/t1338-design/sw/')
for f in os.listdir(D): os.remove(D+f)
H="IDENTIFICATION DIVISION.\n"
CH=H+"FUNCTION-ID. CHANGE.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC 9.\n01 R PIC 9.\nPROCEDURE DIVISION USING P RETURNING R.\n    ADD 1 TO P.\n    MOVE P TO R.\n    GOBACK.\nEND FUNCTION CHANGE.\n"
CC=H+"FUNCTION-ID. CHC.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC 9.\n01 R PIC 9.\nPROCEDURE DIVISION USING P RETURNING R.\n    MOVE 0 TO R.\n    CALL 'KEEP' USING P.\n    MOVE P TO R.\n    GOBACK.\nEND FUNCTION CHC.\n"
WK="01 TB.\n  05 T PIC 9 OCCURS 9 VALUE 0.\n01 S PIC X(9) VALUE 'abcdefghi'.\n01 S2 PIC X(9) VALUE SPACES.\n01 S3 PIC X(3) VALUE '3,4'.\n01 S4 PIC X(8) VALUE SPACES.\n01 Z PIC 99 VALUE 0.\n01 ZA PIC 9 VALUE 0.\n01 ZB PIC 9 VALUE 0.\n"
SHOW='    MOVE @A TO ZA. MOVE @B TO ZB. DISPLAY ZA ZB " " TB " " S2 " " S4 " " Z.\n'
P={
'initialize':'INITIALIZE @A T (@B) REPLACING NUMERIC DATA BY 4','move':'MOVE 3 TO @A T (@B)','add':'ADD 2 TO @A T (@B)','compute':'COMPUTE @A T (@B) = 5',
'divide':'DIVIDE 7 BY 2 GIVING @A REMAINDER T (@B)','unstring':'UNSTRING S3 DELIMITED BY "," INTO @A T (@B)','string':'STRING S (@B:2) "x" DELIMITED BY SIZE INTO S4 WITH POINTER @A',
'inspect':'INSPECT S TALLYING @A FOR CHARACTERS BEFORE S (@B + 4:1)','refmod':'MOVE 3 TO @A S2 (@B:1)','sum':'COMPUTE @A = @B + 1','function':'COMPUTE Z = @B + CHANGE (@A)','functionpass':'ADD CHANGE (@A) TO @B','subscriptfn':'MOVE CHANGE (@A) TO T (@B)','multiply':'MULTIPLY 2 BY @A T (@B)','sum2':'MOVE @B TO @A','stringinto':'STRING S (@B:2) "x" DELIMITED BY SIZE INTO S4 WITH POINTER @A ON OVERFLOW CONTINUE','movearg':'MOVE FUNCTION MAX (@B 0) TO @A T (@B)','initfn':'INITIALIZE T (@B) @A REPLACING NUMERIC DATA BY 4'}
def u(name,ws='',lk='',us='',proc='',env='',fs='',inner='',repo=True,ls=''):
    e='ENVIRONMENT DIVISION.\n'+('CONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION CHANGE.\n' if repo else '')+env
    return H+f'PROGRAM-ID. {name}.\n{e if repo or env else ""}DATA DIVISION.\n'+(f'FILE SECTION.\n{fs}' if fs else '')+(f'WORKING-STORAGE SECTION.\n{ws}' if ws else '')+(f'LINKAGE SECTION.\n{lk}' if lk else '')+f'PROCEDURE DIVISION{" USING "+us if us else ""}.\n{proc}{inner}END PROGRAM {name}.\n'
FE='INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FF ASSIGN TO "ff.dat".\n    SELECT FG ASSIGN TO "fg.dat".\n'
FS='FD FF.\n01 RA PIC 9.\n01 RB PIC 9.\nFD FG.\n01 RC PIC 9.\n'
END='    STOP RUN.\n'; BK='    GOBACK.\n'
def way(w,body):
    b=lambda A,B:body.replace('@A',A).replace('@B',B)
    s=lambda A,B:(f'    MOVE 1 TO {A}.\n'+b(A,B))
    one=lambda ws,A,B,**k:u('MAIN',ws+WK,proc=s(A,B)+END,**k)
    return {
    'same name':lambda:one('01 A PIC 9.\n','A','A'),
    'REDEFINES':lambda:one('01 A PIC 9.\n01 B REDEFINES A PIC 9.\n','A','B'),
    'group and item in it':lambda:one('01 G.\n  05 A PIC 9.\n01 B REDEFINES G.\n  05 B1 PIC 9.\n','A','B1'),
    'RENAMES':lambda:one('01 G.\n  05 A PIC 9.\n  05 C PIC 9.\n  66 B RENAMES A.\n','A','B'),
    'two records of an FD':lambda:one('','RA','RB',env=FE,fs=FS),
    'SAME RECORD AREA':lambda:one('','RA','RC',env=FE+'I-O-CONTROL.\n    SAME RECORD AREA FOR FF FG.\n',fs=FS),
    'SAME AREA':lambda:one('','RA','RC',env=FE+'I-O-CONTROL.\n    SAME AREA FOR FF FG.\n',fs=FS),
    'two records of an SD':lambda:one('','RA','RB',env='INPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT FF ASSIGN TO "ff.dat".\n',fs='SD FF.\n01 RA PIC 9.\n01 RB PIC 9.\n') if 'CHANGE' not in body else '',
    'EXTERNAL described twice':lambda:u('MAIN','01 E EXTERNAL GLOBAL.\n  05 A PIC 9.\n',proc='    MOVE 1 TO A. CALL "INNER".\n'+END,inner=u('INNER','01 E EXTERNAL.\n  05 B PIC 9.\n'+WK,proc=b('A','B')+BK,repo=False)),
    'EXTERNAL file described twice':lambda:u('MAIN','01 X PIC X.\n',proc='    CALL "INNER".\n'+END,env=FE.replace('    SELECT FG ASSIGN TO "fg.dat".\n',''),fs='FD FF EXTERNAL GLOBAL.\n01 A PIC 9.\n',inner=u('INNER',WK,proc=s('A','B')+BK,repo=False,env=FE.replace('    SELECT FG ASSIGN TO "fg.dat".\n',''),fs='FD FF EXTERNAL.\n01 B PIC 9.\n')),
    'GLOBAL and its redefinition, in a contained unit':lambda:u('MAIN','01 A PIC 9 GLOBAL VALUE 1.\n01 G REDEFINES A GLOBAL.\n  05 B PIC 9.\n',proc='    CALL "INNER".\n'+END,inner=u('INNER',WK,proc=b('A','B')+BK,repo=False)),
    'GLOBAL and a parameter which got it':lambda:u('MAIN','01 A PIC 9 GLOBAL VALUE 1.\n',proc='    CALL "INNER" USING A.\n'+END,inner=u('INNER',WK,'01 B PIC 9.\n','B',proc=b('A','B')+BK,repo=False)),
    'EXTERNAL and a parameter which got it':lambda:u('MAIN','01 A PIC 9 EXTERNAL.\n',proc='    MOVE 1 TO A. CALL "SUB" USING A.\n'+END,repo=False)+u('SUB','01 A PIC 9 EXTERNAL.\n'+WK,'01 B PIC 9.\n','B',proc=b('A','B')+BK),
    'two parameters which got one item':lambda:u('MAIN','01 X PIC 9 VALUE 1.\n',proc='    CALL "SUB" USING X X.\n'+END,repo=False)+u('SUB',WK,'01 A PIC 9.\n01 B PIC 9.\n','A B',proc=b('A','B')+BK),
    'a parameter and its redefinition':lambda:u('MAIN','01 X PIC 9 VALUE 1.\n',proc='    CALL "SUB" USING X.\n'+END,repo=False)+u('SUB',WK,'01 A PIC 9.\n01 B REDEFINES A PIC 9.\n','A',proc=b('A','B')+BK),
    'SAME RECORD AREA, LINKAGE with the address of the other record':lambda:u('MAIN',WK,'01 B PIC 9.\n',proc='    SET ADDRESS OF B TO ADDRESS OF RC.\n'+s('RA','B')+END,env=FE+'I-O-CONTROL.\n    SAME RECORD AREA FOR FF FG.\n',fs=FS),
    'SAME AREA, LINKAGE with the address of the other record':lambda:u('MAIN',WK,'01 B PIC 9.\n',proc='    SET ADDRESS OF B TO ADDRESS OF RC.\n'+s('RA','B')+END,env=FE+'I-O-CONTROL.\n    SAME AREA FOR FF FG.\n',fs=FS),
    'an item and LINKAGE with its address':lambda:u('MAIN','01 A PIC 9.\n'+WK,'01 B PIC 9.\n',proc='    SET ADDRESS OF B TO ADDRESS OF A.\n'+s('A','B')+END),
    }
E={}
cnt=0
for pn,pt in P.items():
    body='    '+pt+'.\n'+SHOW
    for i,(wn,fnc) in enumerate(way(0,body).items()):
        t=fnc()
        if not t: continue
        t=t if 'CHANGE (' in t else t.replace('CONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION CHANGE.\n','')
        n=f'{pn}__{i:02d}'; open(D+n+'.cbl','w').write((CH if 'CHANGE (' in t else '')+t); E[n]=[pn,wn]; cnt+=1
# rule 3 of slice 1b: given away, function which calls
KP=H+"PROGRAM-ID. KEEP.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PT POINTER.\n01 F PIC 9 VALUE 0.\nLINKAGE SECTION.\n01 L PIC 9.\n01 M PIC 9.\nPROCEDURE DIVISION USING L.\n    IF F = 0 SET PT TO ADDRESS OF L MOVE 1 TO F GOBACK END-IF.\n    SET ADDRESS OF M TO PT.\n    ADD 1 TO M.\n    GOBACK.\nEND PROGRAM KEEP.\n"
for i,(nm,cl,a,bb) in enumerate([('two records of an FD','','RA','RB'),('SAME RECORD AREA','I-O-CONTROL.\n    SAME RECORD AREA FOR FF FG.\n','RA','RC'),('SAME AREA','I-O-CONTROL.\n    SAME AREA FOR FF FG.\n','RA','RC'),('two files, no clause','','RA','RC')]):
    for v,st in (('one',f'    COMPUTE Z = {bb} + CHC (X).\n'),('mvop',f'    MOVE {bb} TO ZA. COMPUTE Z = CHC (X) + ZA.\n'),('mvfn',f'    MOVE CHC (X) TO ZA. COMPUTE Z = {bb} + ZA.\n')):
        t=CC+u('MAIN','01 X PIC 9 VALUE 5.\n'+WK,proc=f'    MOVE 2 TO {bb}. MOVE 2 TO {a}. CALL "KEEP" USING {a}.\n'+st+'    DISPLAY Z.\n'+END,env=FE+cl,fs=FS).replace('FUNCTION CHANGE','FUNCTION CHC')+KP
        n=f'given_{v}__{i:02d}'; open(D+n+'.cbl','w').write(t); E[n]=['given_'+v,nm]; cnt+=1
for i,(wn,fnc) in enumerate(way(0,'    MOVE 3 TO @A.\n    MOVE 4 TO @B.\n    DISPLAY @A.\n').items()):
    t=fnc()
    if t: os.makedirs(D+f'../gsw/{i:02d}',exist_ok=True); open(D+f'../gsw/{i:02d}/m.cbl','w').write(t.replace('CONFIGURATION SECTION.\nREPOSITORY.\n    FUNCTION CHANGE.\n','')); open(D+f'../gsw/{i:02d}/cobaltite.toml','w').write('[project]\nname = "g"\n[source]\ndialect = "mf"\nformat = "free"\n'); open(D+f'../gsw/{i:02d}/way','w').write(wn)
json.dump(E,open(D+'../sweep.json','w')); print(cnt)
