       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC X(8) VALUE "--------".
       PROCEDURE DIVISION.
           CALL "REC2" USING Z
           GOBACK.
       END PROGRAM MAIN2.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REC2 RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(8) VALUE "ABCDEFGH".
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 LO PIC X.
       LINKAGE SECTION.
       01 P PIC X(8).
       PROCEDURE DIVISION USING P.
           ADD 1 TO D
           IF D = 1
              CALL "REC2" USING W
              DISPLAY "[" W "]"
           ELSE
              MOVE P(3:6) TO W(1:6)
           END-IF
           GOBACK.
       END PROGRAM REC2.
