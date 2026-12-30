       IDENTIFICATION DIVISION.
       PROGRAM-ID. S95.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(6) VALUE "ABCDEF".
       01 N PIC 9V9 VALUE 2.5.
       01 K PIC 9V9 VALUE 2.0.
       PROCEDURE DIVISION.
       MAIN-P.
           DISPLAY T(2:3).
           DISPLAY T(K:2).
           DISPLAY T(N:2).
           DISPLAY "AFTER".
           STOP RUN.
