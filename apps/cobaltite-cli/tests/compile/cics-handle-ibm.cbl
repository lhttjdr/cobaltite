       IDENTIFICATION DIVISION.
       PROGRAM-ID. HNDA.
      * HANDLE CONDITION, IGNORE CONDITION, PUSH HANDLE, POP HANDLE,
      * HANDLE AID and HANDLE ABEND go to labels; an abend in a program
      * which CALL called at link level 1 goes to that of link level 0.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(2) VALUE '99'.
       01 REC PIC X(5).
       01 L PIC S9(4) COMP VALUE 5.
       01 CODE1 PIC X(4).
       01 PROG PIC X(8).
       01 STEP PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       FIRST-PARA.
           EXEC CICS HANDLE CONDITION NOTFND(NOT-FOUND) END-EXEC
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) END-EXEC
           DISPLAY 'not after NOTFND'.
       NOT-FOUND.
           DISPLAY 'NOTFND went to its label'
           EXEC CICS PUSH HANDLE END-EXEC
           EXEC CICS IGNORE CONDITION NOTFND END-EXEC
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) END-EXEC
           DISPLAY 'ignored ' EIBRESP
           EXEC CICS POP HANDLE END-EXEC
           EXEC CICS HANDLE CONDITION ERROR(ANY-ERROR) END-EXEC
           MOVE '01' TO K
           MOVE 2 TO L
           EXEC CICS READ FILE('CUST') INTO(REC) LENGTH(L) RIDFLD(K)
           END-EXEC
           DISPLAY 'not after LENGERR'.
       ANY-ERROR.
           DISPLAY 'ERROR went to its label ' EIBRESP ' ' L
           EXEC CICS HANDLE AID ENTER(KEY-ENTER) END-EXEC
           MOVE 5 TO L
           EXEC CICS RECEIVE INTO(REC) LENGTH(L) END-EXEC
           DISPLAY 'not after ENTER'.
       KEY-ENTER.
           DISPLAY 'ENTER went to its label ' REC
           EXEC CICS HANDLE ABEND LABEL(ABENDED) END-EXEC
           EXEC CICS LINK PROGRAM('HNDB') END-EXEC
           DISPLAY 'not after the abend'.
       ABENDED.
           EXEC CICS ASSIGN ABCODE(CODE1) PROGRAM(PROG) END-EXEC
           DISPLAY 'abend ' CODE1 ' in ' PROG ' ' EIBCALEN
           ADD 1 TO STEP
           IF STEP = 1
               EXEC CICS HANDLE ABEND RESET END-EXEC
               EXEC CICS ABEND ABCODE('SAME') END-EXEC
               DISPLAY 'not after the abend'
           END-IF
           EXEC CICS RETURN END-EXEC.
       END PROGRAM HNDA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. HNDB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PIC X(8).
       01 I PIC X(8).
       PROCEDURE DIVISION.
       B-FIRST.
           EXEC CICS ASSIGN PROGRAM(P) INVOKINGPROG(I) END-EXEC
           DISPLAY 'B ' P ' ' I
           EXEC CICS HANDLE CONDITION NOTFND(B-NOT-FOUND) END-EXEC
           CALL 'HNDC' USING DFHEIBLK DFHEIBLK
           DISPLAY 'not after the abend'
           GOBACK.
       B-NOT-FOUND.
           DISPLAY 'not here'
           GOBACK.
       END PROGRAM HNDB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. HNDC.
       PROCEDURE DIVISION.
           DISPLAY 'C'
           EXEC CICS ABEND ABCODE('HC01') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM HNDC.
