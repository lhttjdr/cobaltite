       IDENTIFICATION DIVISION.
       PROGRAM-ID. SAN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F3 ASSIGN TO F3.
           SELECT F4 ASSIGN TO F4.
       I-O-CONTROL.
           SAME RECORD AREA FOR F3 F4.
       DATA DIVISION.
       FILE SECTION.
       FD F3.
       01 T3.
          05 A3 PIC X(4).
          05 B3 PIC X(4).
       FD F4.
       01 T4 PIC X(8).
       PROCEDURE DIVISION.
           OPEN OUTPUT F3
           MOVE "ABCDEFGH" TO T3
           DISPLAY "before"
           MOVE B3 TO T4
           DISPLAY "[" T4 "]"
           GOBACK.
