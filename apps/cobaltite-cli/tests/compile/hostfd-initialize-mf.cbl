      $SET HOSTFD
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOSTFDI.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat"
               ORGANIZATION SEQUENTIAL FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR.
          05 FA PIC X(3).
          05 FILLER PIC X(3).
          05 FC PIC X(2).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           MOVE "abcdefgh" TO FR
           OPEN OUTPUT F
           INITIALIZE FR
           DISPLAY "[" FR "]"
           CLOSE F
           STOP RUN.
