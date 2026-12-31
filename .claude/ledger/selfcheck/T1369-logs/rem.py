# rem.py: the remedy of each new stop, as the guide tells it: over an item between, with the binary of today
from mx import *
R=[('r-dec','','01 A PIC 9V9 VALUE 1.5.\n01 E PIC 9.9.','MOVE A TO E\n ','E','01 P PIC X(3).','P'),
('r-long','','01 A BINARY-LONG VALUE 12.\n01 E PIC 9(10).','MOVE A TO E\n ','E','01 P PIC X(12).','P'),
('r-xf','','01 A PIC X(3) VALUE "123".\n01 E PIC 9(3).','MOVE A TO E\n ','E','01 P COMP-2.','P'),
('r-edf','','01 A PIC ZZ9.\n01 E PIC 9(3).','MOVE 12 TO A MOVE A TO E\n ','E','01 P COMP-2.','P'),
('r-eight','','01 A PIC X(8) COMP-X VALUE 12.\n01 E PIC 9(18).','MOVE A TO E\n ','E','01 P PIC X(20).','P'),
('r-alpha','','01 A PIC 9(3) VALUE 123.\n01 E PIC X(3).','MOVE A TO E\n ','E','01 P PIC A(3).','P'),
('r-anum','','01 A PIC A(3) VALUE "abc".\n01 E PIC X(3).','MOVE A TO E\n ','E','01 P PIC X(3).','P'),
('r-host','HOST-NUMMOVE','01 A PIC 9(3).\n01 AX REDEFINES A PIC X(3).','MOVE "1a2" TO AX\n IF A IS NOT NUMERIC MOVE 0 TO A END-IF\n ','A','01 P PIC X(4).','P'),
('r-rm','RM','01 A PIC X(2) VALUE "12".\n01 E PIC 9(4).','MOVE FUNCTION NUMVAL(A) TO E\n ','E','01 P PIC 9(4) COMP-3.','P'),
('r-de','DE-EDIT"1"','01 A PIC ZZ9.\n01 E PIC 9(3).','MOVE 23 TO A MOVE FUNCTION NUMVAL(A) TO E\n ','E','01 P PIC 9(5).','P'),
('r-dechars','','01 A PIC S9(3) VALUE -12.\n01 E PIC X(3).','MOVE A TO E\n ','E','01 P.\n 05 Q PIC X(3).','Q'),
('r-grpnum','','01 A.\n 05 B PIC X(3) VALUE "123".','','B','01 P PIC 9(5).','P')]
for n,d,ws,pre,a,l,q in R:
    D='$SET %s\n'%d if d else ''
    open(f'mx/{n}-ch.cbl','w').write(D+P('M',ws,'','',pre+'CHAIN "S" USING '+a)+P('S','01 Z PIC X.',l,' USING P',show(q)))
    print(n,*go(n+'-ch','run'),'| compiled',*go(n+'-ch','compile'))
