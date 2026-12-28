      $SET HOSTFD
      * EXIT PROGRAM GIVING an item of a file which is not open: nothing
      * is read in the program which runs first (HRLHLHPDF907, format 4),
      * and UFI039 is asked in one which was called (HRCDRHCDIR8S).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXITS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat" FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR.
          05 FA PIC X(3).
          05 FB PIC X(4).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING FB OF FR.
           DISPLAY "ON".
           CALL "GIVES".
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM EXITS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat" FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR.
          05 FA PIC X(3).
          05 FB PIC X(4).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING FB OF FR.
       END PROGRAM GIVES.
