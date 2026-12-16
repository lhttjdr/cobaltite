      $SET PERFORM-TYPE"OSVS" STICKY-PERFORM STICKY-LINKAGE"1"
      $SET AREACHECK HOST-NUMMOVE HOST-NUMCOMPARE
      * PERFORM-TYPE"OSVS" (HRCDRHCDIR53): the end of a procedure comes
      * back from any PERFORM which ends there. STICKY-PERFORM
      * (HRCDRHCDIR6T): what was not come back to stays for the next
      * call. STICKY-LINKAGE"1" (HRCDRHCDIR6S): a call unlinks only the
      * parameters.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       01 M PIC 9(3) VALUE 12.
       01 PARAM PIC X VALUE "a".
       PROCEDURE DIVISION.
           PERFORM A THRU A-EXIT
           DISPLAY "BACK"
           MOVE M TO N
           IF M > 5 DISPLAY "M " N END-IF
           CALL "S" USING PARAM
           CALL "S" USING PARAM
           STOP RUN.
       A.
           PERFORM B THRU B-EXIT.
           DISPLAY "AFTER B".
       A-EXIT.
           DISPLAY "A-EXIT".
       B.
           ADD 1 TO N
           IF N = 1 GO TO A-EXIT.
           DISPLAY "B " N.
       B-EXIT.
           DISPLAY "B-EXIT".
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
           IF K = 1
               SET ADDRESS OF LINK-2 TO ADDRESS OF LINK-1
               PERFORM P
               DISPLAY "AFTER P " LINK-2
               GOBACK
           END-IF.
       P.
           DISPLAY "P " K
           IF K = 1 GOBACK.
       Q.
           DISPLAY "Q"
           GOBACK.
       END PROGRAM S.
       END PROGRAM T.
