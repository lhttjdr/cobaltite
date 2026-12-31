       IDENTIFICATION DIVISION.
       PROGRAM-ID. LIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "f1.dat".
           SELECT F2 ASSIGN TO "f2.dat".
           SELECT F3 ASSIGN TO "f3.dat".
           SELECT F4 ASSIGN TO "f4.dat".
       I-O-CONTROL.
           SAME RECORD AREA FOR F1 F2
           SAME AREA FOR F3 F4.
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
       FD F3.
       01 T3 PIC X(8).
       FD F4.
       01 T4 PIC X(8).
       WORKING-STORAGE SECTION.
       01 W1.
          05 E1 PIC X(4).
          05 G1 PIC X(4).
       01 W2 REDEFINES W1.
          05 E2 PIC X(4).
          05 G2 PIC X(4).
       01 W3.
          05 H1 PIC X(4).
          05 H2 PIC X(4).
          66 H12 RENAMES H1.
       PROCEDURE DIVISION.
           MOVE "A" TO A1
           DISPLAY A1
           MOVE "A" TO E1
           DISPLAY E1
           MOVE "A" TO H1
           DISPLAY H1
           MOVE "A" TO T3
           DISPLAY T3
           GOBACK.
