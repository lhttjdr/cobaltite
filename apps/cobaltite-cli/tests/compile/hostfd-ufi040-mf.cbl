      $SET HOSTFD
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOSTFD40.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat" FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR.
          05 FA PIC X(3).
          05 FB PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           DISPLAY "[" FB "]"
           CLOSE F
           STOP RUN.
