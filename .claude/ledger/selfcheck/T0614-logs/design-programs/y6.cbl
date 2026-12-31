       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "x.dat".
           SELECT G ASSIGN TO "y.dat".
           I-O-CONTROL. SAME AREA FOR F G.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(5).
       FD G.
       01 R2 PIC X(5).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
       M.
           OPEN INPUT F. READ F. DISPLAY R2.
           STOP RUN.
