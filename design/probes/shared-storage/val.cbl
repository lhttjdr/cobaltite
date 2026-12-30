       IDENTIFICATION DIVISION.
       PROGRAM-ID. VAL.
       DATA DIVISION.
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
       01 Z1 PIC X(4).
       PROCEDURE DIVISION.
           MOVE "A" TO E1
           DISPLAY G2
           MOVE "A" TO H1
           DISPLAY H2
           DISPLAY H12
           DISPLAY Z1
           GOBACK.
