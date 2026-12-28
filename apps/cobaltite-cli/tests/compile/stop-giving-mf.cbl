      * STOP RUN GIVING in a program which was called ends the run
      * with its item, and not with a RETURN-CODE (HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOPS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       PROCEDURE DIVISION.
           MOVE 3 TO RETURN-CODE.
           DISPLAY "BEFORE".
           CALL "STOPX".
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM STOPS.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOPX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 8.
       PROCEDURE DIVISION.
           MOVE 9 TO T(2).
           MOVE 5 TO RETURN-CODE.
           DISPLAY "IN".
           STOP RUN GIVING T OF G(I).
       END PROGRAM STOPX.

