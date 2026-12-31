       IDENTIFICATION DIVISION.
       PROGRAM-ID. ST2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC X(8) VALUE "ABCDEFGH".
       01 Q1 USAGE POINTER.
       01 Q2 USAGE POINTER.
       01 Q3 REDEFINES Q2 USAGE POINTER.
       01 QT.
          05 QE USAGE POINTER OCCURS 3.
       01 I PIC 9 VALUE 1.
       01 J PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           SET Q1 TO ADDRESS OF G
           SET Q2 Q3 TO Q1
           SET QE(1) TO Q2
           SET QE(2) TO QE(1)
           SET QE(I) TO QE(J)
           SET QE(J) TO QE(J)
           IF QE(2) = ADDRESS OF G AND Q3 = Q1 DISPLAY "same" END-IF
           MOVE 2 TO I
           SET QE(I) TO QE(J)
           SET Q3 TO ADDRESS OF Q2
           IF Q3 = ADDRESS OF Q2 DISPLAY "itself" END-IF
           GOBACK.
