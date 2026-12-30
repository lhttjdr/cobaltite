       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO NM.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(5).
       WORKING-STORAGE SECTION.
       01 NM PIC X(20) VALUE "g6.dat rest".
       PROCEDURE DIVISION.
       M.
           OPEN OUTPUT F. MOVE "aabbb" TO R. WRITE R. CLOSE F.
           DISPLAY "DONE".
           STOP RUN.
