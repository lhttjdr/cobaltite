       IDENTIFICATION DIVISION.
       PROGRAM-ID. CNT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "f1.dat".
       DATA DIVISION.
       FILE SECTION.
       FD F1.
       01 R1.
          05 FILLER PIC X(4).
          05 N PIC 9(2).
       01 R2.
          05 H PIC X(2).
          05 T PIC X OCCURS 1 TO 20 DEPENDING ON N.
       WORKING-STORAGE SECTION.
       01 W1.
          05 FILLER PIC X(4).
          05 M PIC 9(2).
       01 W2 REDEFINES W1.
          05 G PIC X(2).
          05 U PIC X OCCURS 1 TO 4 DEPENDING ON M.
       PROCEDURE DIVISION.
           OPEN OUTPUT F1
           MOVE 3 TO N
           MOVE 3 TO M
           DISPLAY "ran"
           GOBACK.
