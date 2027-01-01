import os
body='''           MOVE 0 TO S P TOT MOVE SPACES TO B
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > {n}
             ADD 1 TO S
             IF S > 1000 MOVE 0 TO S END-IF
             ADD 1.25 TO P
             IF P > 5000 MOVE 0 TO P END-IF
             MOVE A TO B
             COMPUTE TOT = S * 3 + K
           END-PERFORM
           DISPLAY S " " P " " B " " TOT.
'''
items='''       01 K PIC S9(9) COMP-5.
       01 S PIC S9(9) COMP-5.
       01 P PIC S9(7)V99 COMP-3.
       01 B PIC X(20).
       01 TOT PIC S9(9) COMP-5.
'''
left=''.join(f'       01 U{i} PIC X({3+i}).\n       01 V{i} PIC S9(4) COMP-5.\n       01 W{i} PIC X(4) VALUE "ABCD".\n' for i in range(12))
useleft=''.join(f'           IF K = -5 DISPLAY U{i} V{i}.\n' for i in range(12))
def prog(name,sec,extra='',use='',n=200000,b=body):
    ws='       WORKING-STORAGE SECTION.\n       01 A PIC X(20) VALUE "ABC".\n'
    if sec=='WORKING-STORAGE': ws+=items+extra
    else: ws+='       LOCAL-STORAGE SECTION.\n'+items+extra
    return f'       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {name}.\n       DATA DIVISION.\n{ws}       PROCEDURE DIVISION.\n{b.format(n=n)}{use}           STOP RUN.\n'
w=lambda f,t: open(f+'.cbl','w').write(t)
w('ws',prog('WS','WORKING-STORAGE'))
w('ls',prog('LS','LOCAL-STORAGE'))
w('left',prog('LEFT','LOCAL-STORAGE',left,useleft))
call='''           MOVE 0 TO S
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > {n}
             CALL "SUB" USING S
           END-PERFORM
           DISPLAY S.
'''
sub='''       END PROGRAM CALLS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 X1 PIC S9(9) COMP-5.
       01 X2 PIC X(10).
       01 G.
          05 G1 PIC X(5).
          05 FILLER PIC X VALUE "-".
          05 G2 PIC 9(5).
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING L.
           MOVE L TO X1
           ADD 1 TO X1
           MOVE "ABC" TO X2
           MOVE X2 TO G1
           MOVE X1 TO G2
           IF G2 NOT = 0 MOVE X1 TO L.
           GOBACK.
       END PROGRAM SUB.
'''
w('calls',prog('CALLS','WORKING-STORAGE',n=50000,b=call)+sub)
sub2=sub.replace('CALLS','CALLC').replace('           MOVE L TO X1\n','           IF L < 0 GOBACK END-IF\n           MOVE L TO X1\n')
w('callc',prog('CALLC','WORKING-STORAGE',n=50000,b=call)+sub2)
line='''           MOVE 0 TO S
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > {n}
             MOVE K TO L1N
             MOVE A TO L1T
             MOVE L1 TO OUTL
             IF OUTL(1:1) = "Z" DISPLAY OUTL END-IF
           END-PERFORM
           DISPLAY OUTL.
'''
w('filler',prog('FILLR','LOCAL-STORAGE','       01 L1.\n          05 L1N PIC Z(8)9.\n          05 FILLER PIC X(5).\n          05 L1T PIC X(20).\n       01 OUTL PIC X(40).\n',n=50000,b=line))

w('wide',prog('WIDE','LOCAL-STORAGE',''.join(f'       01 Q{i}.\n          05 QA{i} PIC X(5).\n          05 FILLER PIC X.\n' for i in range(300)),''.join(f'           IF K = -5 DISPLAY Q{i}.\n' for i in range(300))))

w('callt',(prog('CALLT','WORKING-STORAGE',n=50000,b=call)+sub).replace('CALLS','CALLT').replace('           MOVE X2 TO G1\n','           MOVE X2 TO G1\n           MOVE G TO X2\n').replace('05 FILLER PIC X VALUE "-".','05 FILLER PIC X.'))

sline='''           MOVE 0 TO S
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > {n}
             STRING "abc" DELIMITED BY SIZE INTO BUF
             ADD 1 TO S
           END-PERFORM
           DISPLAY S.
'''
w('string',prog('STRING','LOCAL-STORAGE','       01 K PIC S9(9) COMP-5.\n       01 S PIC S9(9) COMP-5.\n       01 BUF PIC X(20).\n',n=200000,b=sline))
