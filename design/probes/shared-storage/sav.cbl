       IDENTIFICATION DIVISION.
       PROGRAM-ID. SAV.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F3 ASSIGN TO F3.
           SELECT F4 ASSIGN TO F4.
       I-O-CONTROL.
           SAME AREA FOR F3 F4.
       DATA DIVISION.
       FILE SECTION.
       FD F3.
       01 T3 PIC X(8).
       FD F4.
       01 T4 PIC X(8).
       PROCEDURE DIVISION.
           OPEN OUTPUT F3
           MOVE "12345678" TO T4
           DISPLAY "[" T3 "]"
           WRITE T3
           CLOSE F3
           GOBACK.
