       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE39.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1'.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R PIC X(4).
       PROCEDURE DIVISION.
       DECLARATIVES.
       ERROR-SECTION SECTION.
           USE AFTER STANDARD ERROR PROCEDURE ON OUTPUT.
       ERROR-PARAGRAPH.
           DISPLAY 'RULE run.files.declaratives-after-close yes'.
       END DECLARATIVES.
       MAIN-SECTION SECTION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           MOVE 'ABCD' TO R.
           WRITE R.
           CLOSE F.
           DISPLAY
               'RULE run.files.declaratives-after-close started'.
           WRITE R.
           STOP RUN.
