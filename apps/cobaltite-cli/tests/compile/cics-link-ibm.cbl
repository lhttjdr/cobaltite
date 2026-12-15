       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNKA.
      * LINK starts a program at the next link level, where programs
      * and EXTERNAL records have storage of their own; XCTL starts
      * another one in its place, and RETURN goes back to the LINK,
      * also from a program which CALL called.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AREA1.
          05 N PIC 9(2) VALUE 0.
          05 T PIC X(6) VALUE 'start'.
       01 X PIC X(4) EXTERNAL.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CA PIC X(5).
       PROCEDURE DIVISION.
           DISPLAY 'A ' EIBCALEN ' ' CA
           CALL 'LNKU'
           CALL 'LNKU'
           MOVE 'ext0' TO X
           MOVE 1 TO N
           EXEC CICS LINK PROGRAM('LNKB') COMMAREA(AREA1) END-EXEC
           DISPLAY 'A after B ' N ' ' T ' ' X ' ' EIBCALEN
           CALL 'LNKU'
           EXEC CICS LINK PROGRAM('LNKC') COMMAREA(AREA1) LENGTH(2)
           END-EXEC
           DISPLAY 'A after C ' N ' ' T ' ' EIBCALEN
           EXEC CICS RETURN END-EXEC.
       END PROGRAM LNKA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNKU.
      * Each link level has it anew, and where ALTER made its GO TO go.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       P0.
           ADD 1 TO C.
       P1.
           GO TO P2.
       P2.
           DISPLAY 'U first ' C
           ALTER P1 TO PROCEED TO P3
           GOBACK.
       P3.
           DISPLAY 'U again ' C
           GOBACK.
       END PROGRAM LNKU.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNKB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) EXTERNAL.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 BN PIC 9(2).
          05 BT PIC X(6).
       PROCEDURE DIVISION.
           DISPLAY 'B ' EIBCALEN ' ' BN ' ' BT
           IF X = LOW-VALUES
               DISPLAY 'B has X anew'
           END-IF
           MOVE 'ext1' TO X
           CALL 'LNKU'
           ADD 1 TO BN
           MOVE 'from B' TO BT
           EXEC CICS LINK PROGRAM('LNKD') END-EXEC
           DISPLAY 'B after D ' EIBCALEN ' ' X
           CALL 'LNKE' USING DFHEIBLK DFHCOMMAREA
           DISPLAY 'not after RETURN'
           GOBACK.
       END PROGRAM LNKB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNKD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) EXTERNAL.
       PROCEDURE DIVISION.
           DISPLAY 'D ' EIBCALEN
           IF X = LOW-VALUES
               DISPLAY 'D has X anew'
           END-IF
           CALL 'LNKU'
           GOBACK.
       END PROGRAM LNKD.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNKE.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 EN PIC 9(2).
       PROCEDURE DIVISION.
           DISPLAY 'E ' EN
           ADD 1 TO EN
           EXEC CICS RETURN END-EXEC
           DISPLAY 'not after RETURN'
           GOBACK.
       END PROGRAM LNKE.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNKC.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CN PIC 9(2).
       PROCEDURE DIVISION.
           DISPLAY 'C ' EIBCALEN ' ' CN
           MOVE 50 TO CN
           EXEC CICS XCTL PROGRAM('LNKF') COMMAREA(DFHCOMMAREA)
               LENGTH(2) END-EXEC
           DISPLAY 'not after XCTL'
           GOBACK.
       END PROGRAM LNKC.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNKF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC X(3) VALUE 'fgh'.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 FN PIC 9(2).
       PROCEDURE DIVISION.
           DISPLAY 'F ' EIBCALEN ' ' FN
           ADD 1 TO FN
           CALL 'LNKU'
           EXEC CICS XCTL PROGRAM('LNKG') COMMAREA(G) END-EXEC
           DISPLAY 'not after XCTL'
           GOBACK.
       END PROGRAM LNKF.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. LNKG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 GA PIC X(3).
       PROCEDURE DIVISION.
           DISPLAY 'G ' EIBCALEN ' ' GA
           MOVE 'xyz' TO GA
           CALL 'LNKU'
           GOBACK.
       END PROGRAM LNKG.
