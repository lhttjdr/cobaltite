       IDENTIFICATION DIVISION.
       PROGRAM-ID. CARA.
      * HANDLE ABEND RESET makes an exit active again which CANCEL
      * canceled, or to which an abend went (SC34-7402-00, p. 315);
      * after another CANCEL the abend ends the task.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       01 CODE-OF-ABEND PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS HANDLE ABEND LABEL(EXIT-1) END-EXEC
           EXEC CICS HANDLE ABEND CANCEL END-EXEC
           EXEC CICS HANDLE ABEND RESET END-EXEC
           EXEC CICS ABEND ABCODE('ONE1') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       EXIT-1.
           ADD 1 TO N
           EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
           IF N < 3
               DISPLAY 'exit ' N ' ' CODE-OF-ABEND
           END-IF
           IF N = 1
               EXEC CICS HANDLE ABEND RESET END-EXEC
               EXEC CICS ABEND ABCODE('TWO2') END-EXEC
           END-IF
           IF N = 2
               EXEC CICS HANDLE ABEND CANCEL END-EXEC
               EXEC CICS HANDLE ABEND RESET END-EXEC
               EXEC CICS LINK PROGRAM('CARB') END-EXEC
           END-IF
           DISPLAY 'CARA after ' CODE-OF-ABEND
           EXEC CICS HANDLE ABEND RESET END-EXEC
           EXEC CICS HANDLE ABEND CANCEL END-EXEC
           EXEC CICS ABEND ABCODE('LAST') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM CARA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CARB.
       PROCEDURE DIVISION.
           DISPLAY 'in CARB'
           EXEC CICS HANDLE ABEND RESET END-EXEC
           EXEC CICS ABEND ABCODE('SUBX') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM CARB.
