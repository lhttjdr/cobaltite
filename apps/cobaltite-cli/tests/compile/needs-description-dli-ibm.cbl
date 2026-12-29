      * Without a description of the input nothing is executed: the
      * message is that of EXEC DLI of the first program.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
           DISPLAY "A".
           EXEC DLI CHKP ID('C1') END-EXEC.
           GOBACK.
       END PROGRAM A.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. B.
       PROCEDURE DIVISION.
           DISPLAY "B".
           EXEC CICS RETURN END-EXEC.
           GOBACK.
       END PROGRAM B.
