       IDENTIFICATION DIVISION.
       PROGRAM-ID. FDR.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "f1.dat".
           SELECT F2 ASSIGN TO "f2.dat".
       I-O-CONTROL.
           SAME RECORD AREA FOR F1 F2.
       DATA DIVISION.
       FILE SECTION.
       FD F1.
       01 R1.
          05 A1 PIC X(4).
          05 B1 PIC X(4).
       01 R2.
          05 A2 PIC X(4).
          05 B2 PIC X(4).
       FD F2.
       01 S1.
          05 C1 PIC X(4).
          05 D1 PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F1 F2
           MOVE "ABCDEFGH" TO R1
           MOVE A1 TO B2
           DISPLAY "[" R1 "]"
           MOVE B1 TO D1(1:3)
           DISPLAY "[" R1 "]"
           GOBACK.
