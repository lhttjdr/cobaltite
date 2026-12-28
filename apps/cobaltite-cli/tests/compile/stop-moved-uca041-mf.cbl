      * The status of the run from a binary item, as a MOVE to COMP-5
      * gives it (HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOPM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 B PIC S9(9) COMP VALUE 5.
       PROCEDURE DIVISION.
           DISPLAY "A".
           STOP RUN GIVING B.
       END PROGRAM STOPM.
