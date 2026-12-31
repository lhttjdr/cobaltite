       IDENTIFICATION DIVISION.
       PROGRAM-ID. REC RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(8) VALUE "ABCDEFGH".
       01 D PIC 9 VALUE 0.
       LINKAGE SECTION.
       01 P PIC X(8).
       PROCEDURE DIVISION USING P.
           ADD 1 TO D
           IF D = 1
              CALL "REC" USING W
              DISPLAY "[" W "]"
           ELSE
              MOVE P(1:6) TO W(3:6)
           END-IF
           GOBACK.
       END PROGRAM REC.
