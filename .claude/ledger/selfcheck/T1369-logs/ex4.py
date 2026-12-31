from mx import *
def one(n,t):
    open(f'mx/{n}.cbl','w').write(t); print(n,'| run',*go(n,'run'),'| compiled',*go(n,'compile'),flush=True)
L=lambda tail:'01 PN PIC 9.\n01 P.\n 05 T PIC X OCCURS 1 TO 5 DEPENDING ON PN.'+tail
U='\n 05 U PIC X(2).'
for d in ('','$SET ODOSLIDE\n'):
    x='s' if d else 'n'
    one('q-in-ch'+x,d+P('M','01 A PIC X(8) VALUE "3abcde12".','','','CHAIN "S" USING A')+P('S','','01 P.\n 05 PN PIC 9.\n 05 T PIC X OCCURS 1 TO 5 DEPENDING ON PN.'+U,' USING P','DISPLAY "[" P "][" U "]"'))
    one('q-in-mv'+x,d+P('M','01 A PIC X(8) VALUE "3abcde12".\n01 P.\n 05 PN PIC 9 VALUE 3.\n 05 T PIC X OCCURS 1 TO 5 DEPENDING ON PN.'+U,'','','MOVE A TO P DISPLAY "[" P "][" U "]"'))
    one('q-out-ch'+x,d+P('M','01 N PIC 9 VALUE 3.\n01 A PIC X(7) VALUE "abcde12".','','','CHAIN "S" USING N A')+P('S','',L(U),' USING PN P','DISPLAY "[" P "][" U "]"'))
    one('q-out-mv'+x,d+P('M','01 A PIC X(7) VALUE "abcde12".\n'+L(U),'','','MOVE 3 TO PN MOVE A TO P DISPLAY "[" P "][" U "]"'))
C='''$SET OOCTRL(+P)
CLASS-ID. K DATA IS PROTECTED INHERITS FROM BASE.
OBJECT SECTION.
CLASS-CONTROL.
 K IS CLASS "k"
 BASE IS CLASS "base".
OBJECT-STORAGE SECTION.
01 V PIC 9 VALUE 7.
METHOD-ID. "show".
PROCEDURE DIVISION.
DISPLAY "V " V
EXIT METHOD.
END METHOD "show".
END OBJECT.
END CLASS K.
'''
open('mx/k-cls.cbl','w').write(C)
CC='CLASS-CONTROL.\n K IS CLASS "k".\n'
m='IDENTIFICATION DIVISION.\nPROGRAM-ID. %s.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\n'+CC+'DATA DIVISION.\nWORKING-STORAGE SECTION.\n%s\n%sPROCEDURE DIVISION%s.\n%s.\nSTOP RUN.\nEND PROGRAM %s.\n'
open('mx/k-m.cbl','w').write(m%('M','01 A OBJECT REFERENCE.','','','INVOKE K "new" RETURNING A\nINVOKE A "show"\nCHAIN "S" USING A','M')+m%('S','01 Z PIC X.','LINKAGE SECTION.\n01 P OBJECT REFERENCE.\n',' USING P','DISPLAY "in S"\nIF P = NULL DISPLAY "null" END-IF\nINVOKE P "show"','S'))
r=subprocess.run([B,'run','--dialect','MF','--format','FREE','mx/k-m.cbl','mx/k-cls.cbl'],capture_output=True,text=True); print('k-use',r.returncode,r.stdout.replace('\n','~')[-200:],r.stderr[-500:].replace('\n','~'))
