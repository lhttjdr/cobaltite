      * The status of the run from a packed item, as a MOVE gives it
      * (HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUSM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PIC S9(7) COMP-3 VALUE 6.
       PROCEDURE DIVISION.
           DISPLAY "A".
           GOBACK GIVING P.
       END PROGRAM STATUSM.
