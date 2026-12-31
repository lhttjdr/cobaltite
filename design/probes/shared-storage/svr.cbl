       IDENTIFICATION DIVISION.
       PROGRAM-ID. SVR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R1.
          05 K1 PIC 9 VALUE 1.
       01 R2.
          05 K2 PIC 9 VALUE 2.
       01 Q USAGE POINTER.
       01 Q9 USAGE POINTER.
       01 QT.
          05 QE USAGE POINTER OCCURS 2.
       LINKAGE SECTION.
       01 NODE.
          05 K PIC 9.
       PROCEDURE DIVISION.
           SET QE(1) QE(2) TO NULL
           SET Q TO ADDRESS OF R2
           SET ADDRESS OF NODE TO ADDRESS OF R1
           SET Q9 ADDRESS OF NODE QE(K OF NODE) TO Q
           IF QE(1) = Q DISPLAY "first" END-IF
           IF QE(2) = Q DISPLAY "second" END-IF
           GOBACK.
