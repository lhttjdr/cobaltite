       IDENTIFICATION DIVISION.
       PROGRAM-ID. LABA.
      * An abend in a program at link level 2, which CALL called in a
      * program at link level 2, ends the task, as nothing handles it.
       PROCEDURE DIVISION.
           EXEC CICS LINK PROGRAM('LABB') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM LABA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LABB.
       PROCEDURE DIVISION.
           DISPLAY 'B ' EIBCALEN
           EXEC CICS LINK PROGRAM('LABC') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM LABB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LABC.
       PROCEDURE DIVISION.
           DISPLAY 'C'
           CALL 'LABD' USING DFHEIBLK DFHEIBLK
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM LABC.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LABD.
       PROCEDURE DIVISION.
           DISPLAY 'D'
           EXEC CICS ABEND ABCODE('LV02') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM LABD.
