      * The procedure reads P, sets it, and sets it once more where it
      * goes back to its start: no way of the first MOVE is open.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN "nofile" FILE STATUS FS.
       DATA DIVISION.
       FILE SECTION.
       FD F1 GLOBAL.
       01 R PIC X.
       WORKING-STORAGE SECTION.
       01 FS PIC XX GLOBAL.
       01 G PIC 9 VALUE 1.
       01 P PIC 9 VALUE 0.
       01 Q PIC 9.
       PROCEDURE DIVISION.
       DECLARATIVES.
       DS SECTION.
           USE GLOBAL AFTER ERROR PROCEDURE ON INPUT.
       DP.
           MOVE P TO Q.
           MOVE 5 TO P.
           ADD 1 TO G.
           IF G = 2 MOVE 6 TO P GO TO DP.
       END DECLARATIVES.
       MS SECTION.
       M1.
           CALL "INNE".
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNE.
       PROCEDURE DIVISION.
           OPEN INPUT F1.
           OPEN INPUT F1.
           GOBACK.
       END PROGRAM INNE.
       END PROGRAM OUTE.
