      * Without a description of the input nothing is executed, also
      * where the run would never reach the EXEC CICS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
           DISPLAY "A".
           GOBACK.
       END PROGRAM A.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. B.
       PROCEDURE DIVISION.
           EXEC CICS RETURN END-EXEC.
           GOBACK.
       END PROGRAM B.
