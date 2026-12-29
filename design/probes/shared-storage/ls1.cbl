       IDENTIFICATION DIVISION.
       PROGRAM-ID. LSM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC X(8) VALUE "--------".
       PROCEDURE DIVISION.
           CALL "LSR" USING Z
           GOBACK.
       END PROGRAM LSM.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LSR RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 DEP PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 LO PIC X(8) VALUE "ABCDEFGH".
       LINKAGE SECTION.
       01 P PIC X(8).
       PROCEDURE DIVISION USING P.
           ADD 1 TO DEP
           IF DEP = 1
              CALL "LSR" USING LO
              DISPLAY "[" LO "]"
           ELSE
              MOVE P(3:6) TO LO(1:6)
              DISPLAY "(" LO ")"
           END-IF
           GOBACK.
       END PROGRAM LSR.
