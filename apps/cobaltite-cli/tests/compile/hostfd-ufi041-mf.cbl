      $SET HOSTFD
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOSTFD41.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat" FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 6.
       01 FR.
          05 FA PIC X(3).
          05 FB PIC X(3).
       01 GR PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "one" TO GR
           WRITE GR
           CLOSE F
           OPEN INPUT F
           READ F
           DISPLAY "[" FA "]"
           DISPLAY "[" FB "]"
           CLOSE F
           STOP RUN.
