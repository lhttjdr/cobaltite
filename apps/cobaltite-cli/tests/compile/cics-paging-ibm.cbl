       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSPG.
      * SEND MAP ACCUM PAGING with the mapset of cics-bms-ibm.bms:
      * the pages go into temporary storage, SEND PAGE RELEASE shows
      * the first one and ends the task, and CSPG shows the others as
      * the operator asks, in the description.
       PROCEDURE DIVISION.
           PERFORM 15 TIMES
               EXEC CICS SEND MAP('L') MAPSET('S') MAPONLY ACCUM
                   PAGING ERASE
               END-EXEC
           END-PERFORM
           EXEC CICS SEND PAGE RELEASE TRANSID('NEXT') END-EXEC
           DISPLAY 'not here'
           GOBACK.
