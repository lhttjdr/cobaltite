# ex.py run|compile : single programs, CHAIN (ch) and the MOVE of the same (mv); writes ex-<way>.tsv
import sys,os
from mx import *
def two(n,d,ws,pre,a,l,q,sd='',mvd=None):
    D='$SET %s\n'%d if d else ''; SD='$SET %s\n'%sd if sd else ''
    open(f'mx/{n}-ch.cbl','w').write(D+P('M',ws,'','',pre+'CHAIN "S" USING '+a)+SD+P('S','01 Z PIC X.',l,' USING P',show(q)))
    open(f'mx/{n}-mv.cbl','w').write(D+P('M',ws+'\n'+l,'','',pre+f'MOVE {a} TO P\n '+show(q)))
RX='01 AX REDEFINES A PIC X(%d).'
T=[('d-rm','RM','01 A PIC X(2) VALUE "12".','','A','01 P PIC 9(4).','P'),
('d-rmpack','RM','01 A PIC X(2) VALUE "12".','','A','01 P PIC 9(4) COMP-3.','P'),
('d-rm2','','01 A PIC X(2) VALUE "12".','','A','01 P PIC 9(4).','P','RM'),
('d-sign','SIGNDISCARD','01 A PIC S9(3) VALUE -12.','','A','01 P.\n 05 Q PIC X(3).','Q'),
('d-de','DE-EDIT"1"','01 A PIC ZZ9.\n'+RX%3,'MOVE "123" TO AX\n ','A','01 P PIC 9(5).','P'),
('d-debad','DE-EDIT"1"','01 A PIC ZZ9.\n'+RX%3,'MOVE " 23" TO AX\n ','A','01 P PIC 9(5).','P'),
('d-depoint','DE-EDIT"1"','01 A PIC ZZ9.99.','MOVE 1 TO A\n ','A','01 P PIC 9(5).','P'),
('d-de-ed','DE-EDIT"1"','01 A PIC ZZ9.\n'+RX%3,'MOVE "123" TO AX\n ','A','01 P PIC ZZZ9.9.','P'),
('d-hostbad','HOST-NUMMOVE','01 A PIC 9(3).\n'+RX%3,'MOVE "1a2" TO AX\n ','A','01 P PIC X(4).','P'),
('d-hostok','HOST-NUMMOVE','01 A PIC 9(3) VALUE 123.','','A','01 P PIC X(4).','P'),
('d-hostgrp','HOST-NUMMOVE','01 A PIC 9(3).\n'+RX%3,'MOVE "1a2" TO AX\n ','A','01 P.\n 05 Q PIC X(4).','Q'),
('d-hostnum','HOST-NUMMOVE','01 A PIC 9(3).\n'+RX%3,'MOVE "1a2" TO AX\n ','A','01 P PIC 9(4).','P'),
('d-hostx','HOST-NUMMOVE','01 A PIC X(3) VALUE "1a2".','','A','01 P PIC X(4).','P'),
('d-hostsp','HOST-NUMMOVE SPZERO','01 A PIC 9(3).\n'+RX%3,'MOVE "1 2" TO AX\n ','A','01 P PIC 9(4).','P'),
('d-hostkind','HOST-NUMMOVE','01 A PIC 9V9.\n01 AX REDEFINES A PIC X(2).','MOVE "1a" TO AX\n ','A','01 P PIC X(4).','P'),
('d-acu','TRUNC"ACU"','01 A PIC S9(9) VALUE 1234567.','','A','01 P PIC S9(5) COMP-5.','P'),
('d-acuneg','TRUNC"ACU"','01 A PIC S9(9) VALUE -1234567.','','A','01 P PIC S9(5) COMP-5.','P'),
('d-acux','TRUNC"ACU"','01 A PIC X(7) VALUE "1234567".','','A','01 P PIC S9(5) COMP-5.','P'),
('d-acuxbad','TRUNC"ACU"','01 A PIC X(3) VALUE "1a2".','','A','01 P PIC S9(5) COMP-5.','P'),
('d-acugrp','TRUNC"ACU"','01 A.\n 05 B PIC X(4) VALUE X"87D61200".','','A','01 P PIC S9(5) COMP-5.','P'),
('d-acucomp','TRUNC"ACU"','01 A PIC S9(9) VALUE 1234567.','','A','01 P PIC S9(5) COMP.','P'),
('d-acucx','TRUNC"ACU"','01 A PIC S9(9) VALUE 1234567.','','A','01 P PIC X(2) COMP-5.','P'),
('d-acu-s','','01 A PIC S9(9) VALUE 1234567.','','A','01 P PIC S9(5) COMP-5.','P','TRUNC"ACU"'),
('d-acudia','DIALECT"ACU"','01 A PIC S9(9) VALUE 1234567.','','A','01 P PIC S9(5) COMP-5.','P'),
('d-ent','DIALECT"ENTCOBOL"','01 A PIC 9(3).\n'+RX%3,'MOVE "1a2" TO AX\n ','A','01 P PIC X(4).','P'),
('d-spz','SPZERO','01 A PIC 9(3).\n'+RX%3,'MOVE "  2" TO AX\n ','A','01 P PIC 9(4).','P'),
('d-g','DBCS"1"','01 A PIC G(2) USAGE DISPLAY-1.','','A','01 P PIC X(6).',''),
('d-gx','DBCS"1"','01 A PIC X(4) VALUE "abcd".','','A','01 P PIC G(3) USAGE DISPLAY-1.',''),
('d-xgo','DBCS"1"','01 A PIC X(3) VALUE "abc".','','A','01 P PIC G(3) USAGE DISPLAY-1.',''),
('e-neg0','','01 A PIC S9(3) VALUE -0.\n'+RX%3,'MOVE "00p" TO AX\n ','A','01 P PIC -(4)9.','P'),
('e-gwide','','01 A.\n 05 B PIC X(9) VALUE "123456789".','','A','01 P.\n 05 Q PIC X(4).','Q'),
('e-ws77','','77 A PIC S9(3) COMP-3 VALUE -12.','','A','01 P.\n 05 Q PIC S9(3) COMP-3.\n 05 R PIC X(3).','R'),
('e-redef','','01 A PIC 9(3) VALUE 123.\n01 G REDEFINES A.\n 05 H PIC X(3).','','G','01 P PIC 9(5).','P'),
('e-88','','01 A PIC S9(4) COMP-5 VALUE 5.\n 88 A1 VALUE 5.','','A','01 P PIC 9(5).','P')]
W=[]
def raw(n,t): open(f'mx/{n}-ch.cbl','w').write(t); W.append(n)
def lk(*k): return '\n'.join(k)
AB='01 A PIC X(3) VALUE "abc".\n01 B PIC X(3) VALUE "def".\n01 C PIC X(3) VALUE "ghi".'
PQ=lk('01 P PIC X(3).','01 Q PIC X(3).'); PQR=PQ+'\n01 R PIC X(3).'
raw('s-swap',P('M',AB,'','','CHAIN "S" USING A B')+P('S','',PQ,' USING P Q','DISPLAY "S " P "/" Q\n CHAIN "T" USING Q P')+P('T','',PQ,' USING P Q','DISPLAY "T " P "/" Q'))
raw('s-rot',P('M',AB,'','','CHAIN "S" USING A B C')+P('S','',PQR,' USING P Q R','CHAIN "T" USING R P Q')+P('T','',PQR,' USING P Q R','DISPLAY "T " P "/" Q "/" R'))
raw('s-twice',P('M',AB,'','','CHAIN "S" USING A A')+P('S','',PQ,' USING P Q','MOVE "xyz" TO P\n DISPLAY P "/" Q\n CHAIN "T" USING Q Q')+P('T','',PQ,' USING P Q','DISPLAY "T " P "/" Q'))
raw('s-wide',P('M',AB,'','','CHAIN "S" USING A B')+P('S','',PQ,' USING P Q','CHAIN "T" USING P Q')+P('T','','01 P PIC X(5).\n01 Q PIC X(3).',' USING P Q','DISPLAY "T " P "/" Q'))
raw('s-back',P('M','01 N PIC 9 VALUE 0.\n'+AB,'','','CHAIN "S" USING A B')+P('S','',PQ,' USING P Q','DISPLAY "S " P "/" Q\n IF P = "abc" CALL "U" USING P Q END-IF')+P('U','',PQ,' USING P Q','CHAIN "S" USING Q P'))
raw('p-nope','$SET HOST-NUMMOVE\n'+P('M','01 A PIC 9(3).\n'+RX%3,'','','MOVE "1a2" TO AX\n CHAIN "NOPE" USING A ON EXCEPTION DISPLAY "phrase" END-CHAIN'))
raw('p-kind',P('M','01 A PIC 9V9 VALUE 1.5.','','','DISPLAY "M"\n CHAIN "S" USING A ON EXCEPTION DISPLAY "phrase" END-CHAIN')+P('S','','01 P PIC X(3).',' USING P','DISPLAY "[" P "]"'))
raw('p-unre',P('M','01 A PIC 9V9 VALUE 1.5.','','','IF A > 5 CHAIN "S" USING A END-IF\n DISPLAY "end"')+P('S','','01 P PIC X(3).',' USING P','DISPLAY "[" P "]"'))
raw('p-order',P('M','01 A PIC X(3) VALUE "1 2".\n01 B PIC 9V9 VALUE 1.5.','','','DISPLAY "M"\n CHAIN "S" USING A B')+P('S','','01 P PIC 9(3).\n01 Q PIC X(3).',' USING P Q','DISPLAY "[" P "]"'))
raw('p-ws','IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC S9(3) COMP-3 VALUE -12.\nPROCEDURE DIVISION.\nCHAIN "S" USING A.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P.\n 05 Q PIC S9(3) COMP-3.\nPROCEDURE DIVISION CHAINING P.\nDISPLAY "[" Q "]" UPON CONSOLE.\nSTOP RUN.\nEND PROGRAM S.\n')
if __name__=='__main__':
    way=sys.argv[1]
    for t in T: two(t[0],*t[1:])
    with open(f'ex-{way}.tsv','w') as f:
        for t in T: 
            c,m=go(t[0]+'-ch',way),go(t[0]+'-mv',way); f.write('\t'.join([t[0],*c,*m,'same' if c==m else 'DIFF'])+'\n')
        for n in W: f.write('\t'.join([n,*go(n+'-ch',way)])+'\n')
