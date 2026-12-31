       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC X(8) VALUE "--------".
       PROCEDURE DIVISION.
           CALL "CON2" USING Z
           GOBACK.
       END PROGRAM MAIC.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CON2 RECURSIVE.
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
              CALL "CON2" USING BY CONTENT W
              DISPLAY "[" W "]"
           ELSE
              MOVE P(3:6) TO W(1:6)
           END-IF
           GOBACK.
       END PROGRAM CON2.
