       IDENTIFICATION DIVISION.
       PROGRAM-ID. FAILURE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X OCCURS 3.
       01 I PIC 9 VALUE 4.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE".
           MOVE "A" TO E(I).
           DISPLAY "AFTER".
           STOP RUN.
