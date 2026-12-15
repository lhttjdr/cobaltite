       IDENTIFICATION DIVISION.
       PROGRAM-ID. LSTA.
      * STOP RUN in a program at link level 2, which CALL called in a
      * program at link level 1, ends the run with its RETURN-CODE.
       PROCEDURE DIVISION.
           MOVE 4 TO RETURN-CODE
           EXEC CICS LINK PROGRAM('LSTB') END-EXEC
           DISPLAY 'not after STOP RUN'
           GOBACK.
       END PROGRAM LSTA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LSTB.
       PROCEDURE DIVISION.
           DISPLAY 'B ' EIBCALEN
           CALL 'LSTC' USING DFHEIBLK DFHEIBLK
           DISPLAY 'not after STOP RUN'
           GOBACK.
       END PROGRAM LSTB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LSTC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AREA1 PIC X(3) VALUE 'abc'.
       PROCEDURE DIVISION.
           DISPLAY 'C'
           EXEC CICS LINK PROGRAM('LSTD') COMMAREA(AREA1) END-EXEC
           DISPLAY 'not after STOP RUN'
           GOBACK.
       END PROGRAM LSTC.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LSTD.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 DA PIC X(3).
       PROCEDURE DIVISION.
           DISPLAY 'D ' EIBCALEN ' ' DA
           MOVE 7 TO RETURN-CODE
           STOP RUN.
       END PROGRAM LSTD.
