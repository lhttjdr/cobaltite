       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "stdout".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(5).
       WORKING-STORAGE SECTION.
       01 FS PIC XX VALUE "--".
       PROCEDURE DIVISION.
       M.
           OPEN OUTPUT F. MOVE "aabbb" TO R. WRITE R. CLOSE F.
           DISPLAY "DONE".
           STOP RUN.
