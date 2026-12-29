      * A USE GLOBAL procedure, performed for the OPEN of a contained
      * program: G goes to that program, G and N to the next execution
      * of the procedure and to the statement behind the CALL.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTR.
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
       01 G PIC 9 GLOBAL.
       01 H PIC 9.
       01 N PIC 9.
       PROCEDURE DIVISION.
       DECLARATIVES.
       DS SECTION.
           USE GLOBAL AFTER ERROR PROCEDURE ON INPUT.
       DP.
           MOVE G TO H.
           ADD 1 TO G.
           IF G = 2 GO TO DP.
           ADD 1 TO N.
       END DECLARATIVES.
       MS SECTION.
       M1.
           MOVE 1 TO G N.
           CALL "INNR".
           DISPLAY G N.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNR.
       PROCEDURE DIVISION.
           OPEN INPUT F1.
           DISPLAY G.
           OPEN INPUT F1.
           GOBACK.
       END PROGRAM INNR.
       END PROGRAM OUTR.
