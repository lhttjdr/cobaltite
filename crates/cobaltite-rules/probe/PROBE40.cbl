       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE40.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1'.
       DATA DIVISION.
       FILE SECTION.
       FD  F IS GLOBAL.
       01  R PIC X(4).
       WORKING-STORAGE SECTION.
       01  N PIC 9 IS GLOBAL VALUE 0.
       PROCEDURE DIVISION.
       DECLARATIVES.
       ERROR-SECTION SECTION.
           USE GLOBAL AFTER STANDARD ERROR PROCEDURE ON F.
       ERROR-PARAGRAPH.
           IF N = 0
               MOVE 1 TO N
               DISPLAY
               'RULE run.files.first-declarative for-the-file'.
       END DECLARATIVES.
       MAIN-SECTION SECTION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           CALL 'INNER4'.
           CLOSE F.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER4.
       PROCEDURE DIVISION.
       DECLARATIVES.
       ERROR-SECTION SECTION.
           USE AFTER STANDARD ERROR PROCEDURE ON OUTPUT.
       ERROR-PARAGRAPH.
           IF N = 0
               MOVE 2 TO N
               DISPLAY 'RULE run.files.first-declarative innermost'.
       END DECLARATIVES.
       MAIN-SECTION SECTION.
       MAIN-PARAGRAPH.
           READ F AT END MOVE 3 TO N.
           EXIT PROGRAM.
       END PROGRAM INNER4.
       END PROGRAM PROBE40.
