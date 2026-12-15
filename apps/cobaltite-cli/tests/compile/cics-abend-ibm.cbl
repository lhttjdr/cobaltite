       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSA.
      * The task is started without a COMMAREA, which the program can
      * pass on; a condition which nothing handles ends the task with
      * the abend which CICS gives for it.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(2) VALUE '99'.
       01 REC PIC X(5).
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CA PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY EIBCALEN
           CALL 'CICSB' USING DFHEIBLK DFHCOMMAREA
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM CICSA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSB.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CB PIC X(4).
       PROCEDURE DIVISION.
           IF ADDRESS OF DFHCOMMAREA = NULL
               DISPLAY 'no COMMAREA' EIBCALEN
           END-IF
           GOBACK.
       END PROGRAM CICSB.
