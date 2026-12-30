       IDENTIFICATION DIVISION.
       PROGRAM-ID. CNU.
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
          05 FILLER PIC X(4).
          05 N PIC 9(2).
       FD F2.
       01 S1.
          05 H PIC X(2).
          05 T PIC X OCCURS 1 TO 20 DEPENDING ON N.
       PROCEDURE DIVISION.
           OPEN OUTPUT F1
           MOVE 3 TO N
           DISPLAY "ran"
           GOBACK.
