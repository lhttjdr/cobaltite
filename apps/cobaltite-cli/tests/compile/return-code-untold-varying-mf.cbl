      * RETURN-CODE beyond 4 bytes without a platform by PERFORM
      * VARYING (HRCDRHCDIR5S) stops the run in its round.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNTOLD.
       PROCEDURE DIVISION.
           PERFORM A VARYING RETURN-CODE FROM 1 BY 1
               UNTIL RETURN-CODE > 2.
           IF RETURN-CODE = 3 DISPLAY "THREE" END-IF.
           PERFORM B VARYING RETURN-CODE FROM 2147483647 BY 1
               UNTIL RETURN-CODE > 2147483647.
           DISPLAY "AFTER".
           STOP RUN.
       A.
           DISPLAY "FITS".
       B.
           DISPLAY "LAST".
