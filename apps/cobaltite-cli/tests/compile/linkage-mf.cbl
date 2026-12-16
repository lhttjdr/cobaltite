      * Without STICKY-LINKAGE each call unlinks the records of the
      * LINKAGE SECTION which are not parameters (HRCDRHCDIR6S).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PARAM PIC X VALUE "a".
       PROCEDURE DIVISION.
           CALL "S" USING PARAM
           CALL "S" USING PARAM
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC 9 VALUE 0.
       LINKAGE SECTION.
       01 LINK-1 PIC X.
       01 LINK-2 PIC X.
       PROCEDURE DIVISION USING LINK-1.
           ADD 1 TO K
           IF K = 1 SET ADDRESS OF LINK-2 TO ADDRESS OF LINK-1 END-IF
           IF ADDRESS OF LINK-2 = NULL
               DISPLAY "UNLINKED"
           ELSE
               DISPLAY LINK-1 LINK-2
           END-IF
           EXIT PROGRAM.
       END PROGRAM S.
       END PROGRAM T.
