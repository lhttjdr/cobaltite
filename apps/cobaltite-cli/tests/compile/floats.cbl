       IDENTIFICATION DIVISION.
       PROGRAM-ID. FLOATS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 F1 COMP-1 VALUE 1.5E0.
       01 F2 COMP-2.
       01 N PIC S9(5)V9(5).
       PROCEDURE DIVISION.
           COMPUTE F2 = F1 / 3.
           MOVE F2 TO N.
           DISPLAY N.
           COMPUTE F2 = F2 ** 0.5 + 1.0E2.
           MOVE F2 TO N.
           DISPLAY N.
           IF F2 > F1 DISPLAY "GREATER" END-IF.
           DISPLAY F1.
           STOP RUN.
