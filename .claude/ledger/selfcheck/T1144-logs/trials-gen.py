import re,sys
src=open('/home/demo/Workspaces/koopa-rs-t1144/apps/cobaltite-cli/tests/user_function_cases.rs').read()
def fn(name,data,link,using,body):
    h=('USING %s RETURNING R'%using) if using else 'RETURNING R'
    return f"IDENTIFICATION DIVISION.\nFUNCTION-ID. {name}.\nDATA DIVISION.\n{data}LINKAGE SECTION.\n{link}PROCEDURE DIVISION {h}.\n{body}    GOBACK.\nEND FUNCTION {name}.\n"
n=lambda name,body,r='PIC 9(4)':fn(name,'',f'01 P PIC 9(4).\n01 R {r}.\n','P',body)
F=(fn('ADDUP','','01 P1 PIC 9(4).\n01 P2 PIC 9(4).\n01 R PIC 9(5).\n','P1 P2','    COMPUTE R = P1 + P2.\n')
 +n('SHOW','    DISPLAY "ACTIVATED " P.\n    MOVE P TO R.\n')+n('SAME','    MOVE P TO R.\n')
 +n('CHANGE','    DISPLAY "CHANGED".\n    MOVE 3 TO P.\n    MOVE 7 TO R.\n')
 +fn('COUNT','WORKING-STORAGE SECTION.\n01 W PIC 9(4) VALUE 0.\n','01 R PIC 9(4).\n','','    ADD 1 TO W.\n    DISPLAY "COUNTED " W.\n    MOVE W TO R.\n')
 +fn('PAIR','','01 P PIC 9(4).\n01 R.\n   05 RA PIC 9(2).\n   05 RB PIC 9(2).\n','P','    MOVE P TO RA.\n    MOVE 7 TO RB.\n'))
I='01 A PIC 9 VALUE 0.\n01 B PIC 9 VALUE 0.\n01 X PIC 9(4) VALUE 5.\n01 Y PIC 9(4) VALUE 5.\n01 Z PIC 9(5) VALUE 0.\n01 C PIC X(4) VALUE "abcd".\n01 N PIC 9(12) VALUE 2.\n01 I PIC 9(4) VALUE 1.\n01 FL PIC 9 VALUE 1.\n   88 F-ON VALUE 1.\n'
T=[l.rstrip('\n').split('|') for l in open('trials.txt') if l.strip() and l[0]!='#']
for name,st,*_ in T:
    open(f'{sys.argv[1]}/{name}.cbl','w').write(F+'IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nREPOSITORY.\n'+''.join(f'    FUNCTION {x}.\n' for x in ('ADDUP','SHOW','SAME','CHANGE','COUNT','PAIR'))+'DATA DIVISION.\nWORKING-STORAGE SECTION.\n'+I+'PROCEDURE DIVISION.\nM-BEGIN.\n    '+st.replace(' ~ ','\n    ')+'\n    DISPLAY "END".\n    STOP RUN.\nEND PROGRAM M.\n')
