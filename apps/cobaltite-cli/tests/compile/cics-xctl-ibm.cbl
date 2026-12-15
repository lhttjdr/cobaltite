       IDENTIFICATION DIVISION.
       PROGRAM-ID. XCTA.
      * XCTL at link level 0: the task goes on with another program,
      * which can be the first one again, anew, and ends with the
      * RETURN-CODE of the last one.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(3) VALUE 'one'.
       01 K PIC 9 VALUE 0.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CA PIC X(3).
       PROCEDURE DIVISION.
           ADD 1 TO K
           DISPLAY 'A ' EIBCALEN ' ' K
           IF EIBCALEN = 0
               EXEC CICS XCTL PROGRAM('XCTB') COMMAREA(W) END-EXEC
           END-IF
           DISPLAY 'A again ' CA
           MOVE 3 TO RETURN-CODE
           EXEC CICS XCTL PROGRAM('XCTC') END-EXEC
           DISPLAY 'not after XCTL'
           GOBACK.
       END PROGRAM XCTA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. XCTB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 BW PIC X(3) VALUE 'two'.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 BA PIC X(3).
       PROCEDURE DIVISION.
           DISPLAY 'B ' EIBCALEN ' ' BA
           CALL 'XCTD' USING DFHEIBLK DFHEIBLK BW
           DISPLAY 'not after XCTL'
           GOBACK.
       END PROGRAM XCTB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. XCTD.
      * XCTL in a program which CALL called.
       LINKAGE SECTION.
       01 DW PIC X(3).
       PROCEDURE DIVISION USING DW.
           DISPLAY 'D ' DW
           EXEC CICS XCTL PROGRAM('XCTA') COMMAREA(DW) END-EXEC
           DISPLAY 'not after XCTL'
           GOBACK.
       END PROGRAM XCTD.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. XCTC.
       PROCEDURE DIVISION.
           DISPLAY 'C ' EIBCALEN
           MOVE 5 TO RETURN-CODE
           GOBACK.
       END PROGRAM XCTC.
