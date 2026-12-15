       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSF.
      * RETURN in a program which CALL called ends the task, with the
      * RETURN-CODE of the first program.
       PROCEDURE DIVISION.
           MOVE 3 TO RETURN-CODE
           CALL 'CICSG' USING DFHEIBLK DFHEIBLK
           DISPLAY 'not after RETURN'
           GOBACK.
       END PROGRAM CICSF.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSG.
       PROCEDURE DIVISION.
           DISPLAY 'in G'
           MOVE 5 TO RETURN-CODE
           EXEC CICS RETURN END-EXEC
           DISPLAY 'not after RETURN'
           GOBACK.
       END PROGRAM CICSG.
