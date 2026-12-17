       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSCH.
      * The chain request of CSPG (SC33-0511-1 (1991) p. 127): the
      * transaction is started at the terminal when the task has
      * ended, here by STOP RUN, and CSPG goes on after it. Output of
      * TERMINAL is shown at once; with RELEASE the message is a new
      * level of the chain.
       PROCEDURE DIVISION.
           PERFORM 15 TIMES
               EXEC CICS SEND MAP('L') MAPSET('S') MAPONLY ACCUM
                   PAGING ERASE
               END-EXEC
           END-PERFORM
           EXEC CICS SEND PAGE END-EXEC
           DISPLAY 'first'
           STOP RUN.
       END PROGRAM CICSCH.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHR.
       PROCEDURE DIVISION.
           DISPLAY 'R ' EIBTRNID ' ' EIBTRMID
           EXEC CICS SEND MAP('L') MAPSET('S') MAPONLY ERASE END-EXEC
           EXEC CICS RETURN END-EXEC.
       END PROGRAM CHR.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHQ.
       PROCEDURE DIVISION.
           EXEC CICS SEND MAP('L') MAPSET('S') MAPONLY ACCUM PAGING
               ERASE
           END-EXEC
           EXEC CICS SEND PAGE RELEASE END-EXEC
           DISPLAY 'not here'
           GOBACK.
       END PROGRAM CHQ.
