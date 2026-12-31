# ex2.py run|compile [names]: more single programs
import sys
import ex
from ex import *
W.clear()
T=[('g-obj','','01 A OBJECT REFERENCE.','','A','01 P OBJECT REFERENCE.',''),
('g-objx','','01 A OBJECT REFERENCE.','','A','01 P PIC X(8).',''),
('g-xobj','','01 A PIC X(3) VALUE "abc".','','A','01 P OBJECT REFERENCE.',''),
('g-odor','','01 A.\n 05 N PIC 9 VALUE 4.\n 05 B PIC X(4) VALUE "wxyz".','','A','01 P.\n 05 PN PIC 9.\n 05 PB PIC X OCCURS 1 TO 5 DEPENDING ON PN.','P'),
('g-odosn','','01 A.\n 05 N PIC 9 VALUE 2.\n 05 B PIC X OCCURS 1 TO 5 DEPENDING ON N.','MOVE "a" TO B(1) MOVE "b" TO B(2)\n ','A','01 P PIC X(8) JUSTIFIED.','P'),
('g-odoel','','01 N PIC 9 VALUE 3.\n01 R.\n 05 B PIC 9 OCCURS 1 TO 5 DEPENDING ON N.','MOVE 7 TO B(2)\n ','B(2)','01 P PIC 9(3).','P'),
('g-ebig','','01 A PIC S9(9)V99 VALUE -1234.56.','','A','01 P PIC S9(3).','P'),
('g-dbcs3','DBCS"3"','01 A PIC G(2) USAGE DISPLAY-1.','MOVE SPACES TO A\n ','A','01 P PIC X(6).',''),
('g-dbcsgx','DBCS"3"','01 A PIC X(4) VALUE "abcd".','','A','01 P PIC G(3) USAGE DISPLAY-1.',''),
('g-dbcsodd','DBCS"3"','01 A PIC X(3) VALUE "abc".','','A','01 P PIC G(3) USAGE DISPLAY-1.',''),
('g-dbcsn','DBCS"3"','01 A PIC 9(4) VALUE 12.','','A','01 P PIC G(3) USAGE DISPLAY-1.',''),
('g-dbcsgrp','DBCS"3"','01 A PIC G(2) USAGE DISPLAY-1.','MOVE SPACES TO A\n ','A','01 P.\n 05 Q PIC X(6).','Q'),
('g-os390','DIALECT"OS390" SOURCEFORMAT"FREE"','01 A PIC 9(3).\n'+RX%3,'MOVE "1a2" TO AX\n ','A','01 P PIC X(4).','P'),
('g-xnum','','01 A PIC X(3) VALUE "1a2".','','A','01 P PIC 9(3).','P'),
('g-fnum','','01 A COMP-2 VALUE 12.75.','','A','01 P PIC S9(3)V9 COMP-3.','P'),
('g-spfl','','01 A PIC X(5) VALUE " 12".','','A','01 P PIC 9(5).','P')]
raw('s-ref',P('M','01 A PIC S9(3) VALUE -12.','','','CALL "V" USING A')+P('V','','01 L PIC S9(3).',' USING L','CHAIN "S" USING L')+P('S','','01 P.\n 05 Q PIC S9(3).',' USING P','DISPLAY "[" Q "]" UPON CONSOLE'))
raw('s-bigger',P('M','01 G.\n 05 B PIC X(20) VALUE "abcdefghijklmnopqrst".\n01 C PIC X(3) VALUE "xyz".','','','CHAIN "S" USING G C')+P('S','','01 P PIC X(20).\n01 Q PIC X(3).',' USING P Q','CHAIN "T" USING Q P')+P('T','','01 P PIC X(20).\n01 Q PIC X(9).',' USING P Q','DISPLAY "[" P "/" Q "]"'))
raw('s-sub',P('M','01 I PIC 9 VALUE 7.\n01 X PIC X(3) VALUE "1 2".\n01 R.\n 05 A OCCURS 3 PIC 9.','','','DISPLAY "M"\n CHAIN "S" USING X A(I)')+P('S','','01 P PIC 9(3).\n01 Q PIC 9.',' USING P Q','DISPLAY "in"'))
raw('s-hostord','$SET HOST-NUMMOVE\n'+P('M','01 A PIC 9(3).\n'+RX%3+'\n01 X PIC X(3) VALUE "1 2".','','','MOVE "1a2" TO AX\n CHAIN "S" USING X A')+P('S','','01 P PIC 9(3).\n01 Q PIC X(3).',' USING P Q','DISPLAY "in"'))
if __name__=='__main__':
    way=sys.argv[1]; out=open(f'{sys.argv[2]}-{way}.tsv','w') if len(sys.argv)>2 else sys.stdout
    for t in T: two(t[0],*t[1:])
    for t in T:
        c,m=go(t[0]+'-ch',way),go(t[0]+'-mv',way); out.write('\t'.join([t[0],*c,*m])+'\n')
    for n in W: out.write('\t'.join([n,*go(n+'-ch',way)])+'\n')
