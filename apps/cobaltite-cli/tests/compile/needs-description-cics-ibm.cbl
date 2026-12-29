      * Without a description of the input nothing is executed: the
      * message is that of the first EXEC CICS, not of EXEC SQL.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. A.
       PROCEDURE DIVISION.
           DISPLAY "A".
           EXEC SQL COMMIT END-EXEC.
           GOBACK.
       END PROGRAM A.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. B.
       PROCEDURE DIVISION.
           DISPLAY "B".
           EXEC CICS RETURN END-EXEC.
           GOBACK.
       END PROGRAM B.
