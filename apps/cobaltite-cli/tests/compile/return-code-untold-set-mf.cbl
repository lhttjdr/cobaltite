      * RETURN-CODE beyond 4 bytes without a platform by SET
      * (HRCDRHCDIR5S) stops the run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNTOLD.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE".
           SET RETURN-CODE TO 5000000000.
           DISPLAY "AFTER".
           STOP RUN.
