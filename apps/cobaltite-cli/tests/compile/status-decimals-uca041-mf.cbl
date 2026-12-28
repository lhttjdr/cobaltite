      * The status of the run from an item with decimals, as a MOVE to an
      * integer gives it (HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUSD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC S9(7)V99 COMP-5 VALUE 14.50.
       PROCEDURE DIVISION.
           DISPLAY "A".
           GOBACK GIVING V.
       END PROGRAM STATUSD.
