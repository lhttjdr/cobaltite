      * RETURN-CODE beyond 4 bytes without a platform by a numeric function
      * (HRCDRHCDIR5S) stops the run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNTOLD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC S9(11)V99 VALUE 5000000000.5.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE".
           MOVE FUNCTION INTEGER(V) TO RETURN-CODE.
           DISPLAY "AFTER".
           STOP RUN.
