       IDENTIFICATION DIVISION.
       PROGRAM-ID. DECLARATIVES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "DATA.SEQ".
           SELECT G ASSIGN TO "MISSING".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       FD G.
       01 Q PIC X(4).
       WORKING-STORAGE SECTION.
       01 TIMES PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       DECLARATIVES.
       ON-F SECTION.
           USE AFTER STANDARD ERROR PROCEDURE ON F.
       ON-F-1.
           ADD 1 TO TIMES.
           DISPLAY "ERROR ON F " TIMES.
       ON-G SECTION.
           USE AFTER ERROR PROCEDURE ON INPUT.
       ON-G-1.
           DISPLAY "ERROR ON INPUT".
       END DECLARATIVES.
       MAIN SECTION.
       FIRST-ONE.
           OPEN OUTPUT F.
           MOVE "ABCD" TO R.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
           DISPLAY "READ " R.
           READ F.
           DISPLAY "AFTER THE END".
           READ F.
           CLOSE F.
           OPEN INPUT G.
           DISPLAY "AFTER OPEN".
           CLOSE F.
           DISPLAY "DONE " TIMES.
           STOP RUN.
