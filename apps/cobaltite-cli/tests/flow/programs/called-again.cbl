      * A program called again before it came back, by a program which one in it calls (HRLHLHPDF306): next-call.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. AGAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 5.
       LOCAL-STORAGE SECTION.
       01 LS PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           DISPLAY N.
           IF N NOT = 1
              MOVE 1 TO N
              CALL "INNER"
              MOVE 0 TO N
           END-IF.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           CALL "OTHER".
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM AGAIN.
