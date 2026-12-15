       IDENTIFICATION DIVISION.
       PROGRAM-ID. STA.
      * START: the tasks come after this one, the one which is due
      * first first, and of those which are due at the same time the
      * one which was started first. Each starts with its program at
      * link level 0, which has its storage as at first.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC 9 VALUE 0.
       01 W PIC X(5) VALUE 'hello'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           ADD 1 TO K
           DISPLAY 'A ' EIBTRNID ' ' K ' ' W
           IF EIBTRNID = 'T4'
               MOVE 4 TO RETURN-CODE
               EXEC CICS RETURN END-EXEC
           END-IF
           MOVE 'again' TO W
           EXEC CICS GETMAIN SET(P) LENGTH(4) END-EXEC
           EXEC CICS START TRANSID('T3') INTERVAL(5) END-EXEC
           EXEC CICS START TRANSID('T2') FROM(W) TERMID('TRM2')
           END-EXEC
           EXEC CICS LINK PROGRAM('STL') END-EXEC
           DISPLAY 'A back'
           MOVE 9 TO RETURN-CODE
           EXEC CICS RETURN END-EXEC
           DISPLAY 'not after RETURN'
           GOBACK.
       END PROGRAM STA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. STL.
      * START in a program which LINK started.
       PROCEDURE DIVISION.
           EXEC CICS START TRANSID('T4') END-EXEC
           DISPLAY 'L'
           EXEC CICS RETURN END-EXEC.
       END PROGRAM STL.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. STB.
      * What START gave, and STOP RUN in a program which CALL called in
      * a level of LINK, while a task comes after this one: the task
      * ends.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(5).
       01 S PIC XX.
       PROCEDURE DIVISION.
           EXEC CICS RETRIEVE INTO(R) END-EXEC
           EXEC CICS ASSIGN STARTCODE(S) END-EXEC
           DISPLAY 'B ' EIBTRNID ' ' EIBTRMID ' ' R ' ' S
           EXEC CICS LINK PROGRAM('STE') END-EXEC
           DISPLAY 'not after STOP RUN'
           GOBACK.
       END PROGRAM STB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. STE.
       PROCEDURE DIVISION.
           EXEC CICS HANDLE CONDITION ERROR END-EXEC
           DISPLAY 'E ' EIBCALEN
           CALL 'STD'
           DISPLAY 'not after STOP RUN'
           GOBACK.
       END PROGRAM STE.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. STD.
       PROCEDURE DIVISION.
           DISPLAY 'D'
           STOP RUN.
       END PROGRAM STD.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. STC.
      * The last task: the run ends with the RETURN-CODE of its
      * program.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(5).
       01 C PIC S9(8) COMP.
       PROCEDURE DIVISION.
           EXEC CICS RETRIEVE INTO(R) RESP(C) END-EXEC
           DISPLAY 'C ' EIBTRNID ' ' C
           MOVE 6 TO RETURN-CODE
           GOBACK.
       END PROGRAM STC.
