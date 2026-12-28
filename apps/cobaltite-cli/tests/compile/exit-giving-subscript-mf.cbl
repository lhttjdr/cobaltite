      * EXIT PROGRAM GIVING evaluates its item in a program which was
      * called: a wrong subscript ends the run (HRLHLHPDF907, format 4).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINX.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE".
           CALL "SUBX".
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM MAINX.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 9.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 12.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING T OF G(I).
       END PROGRAM SUBX.
