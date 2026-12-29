      * Without a description of the input nothing is executed: the
      * message is that of EXEC CICS, though EXEC DLI is before it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
           DISPLAY "A".
           EXEC DLI CHKP ID('C1') END-EXEC.
           EXEC CICS RETURN END-EXEC.
           GOBACK.
       END PROGRAM A.
