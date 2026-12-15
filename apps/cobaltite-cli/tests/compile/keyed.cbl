       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEYED.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT IX ASSIGN TO "DATA.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K ALTERNATE RECORD KEY IS A WITH DUPLICATES
               FILE STATUS IS ST.
       DATA DIVISION.
       FILE SECTION.
       FD IX.
       01 R.
          02 K PIC X(3).
          02 A PIC X.
          02 V PIC 99.
       WORKING-STORAGE SECTION.
       01 ST PIC XX.
       01 I PIC 99.
       01 KEYS PIC X(18) VALUE "C01A02B03A04E05C01".
       PROCEDURE DIVISION.
           OPEN OUTPUT IX.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 6
               MOVE KEYS((I - 1) * 3 + 1:3) TO K
               MOVE KEYS((I - 1) * 3 + 1:1) TO A
               MOVE I TO V
               WRITE R INVALID KEY DISPLAY "DUPLICATE " K " " ST
               END-WRITE
           END-PERFORM.
           CLOSE IX.
           OPEN I-O IX.
           MOVE "B03" TO K.
           READ IX KEY IS K INVALID KEY DISPLAY "NOT FOUND " ST.
           DISPLAY "BY KEY " R " " ST.
           MOVE "ZZZ" TO K.
           READ IX INVALID KEY DISPLAY "NOT FOUND " ST.
           MOVE "A" TO A.
           READ IX KEY IS A.
           DISPLAY "BY ALTERNATE " R " " ST.
           READ IX NEXT.
           DISPLAY "NEXT " R " " ST.
           MOVE 99 TO V.
           REWRITE R.
           DISPLAY "REWRITE " ST.
           MOVE "B03" TO K.
           DELETE IX.
           DISPLAY "DELETE " ST.
           DELETE IX INVALID KEY DISPLAY "DELETED BEFORE " ST.
           UNLOCK IX.
           DISPLAY "UNLOCK " ST.
           MOVE "B" TO K.
           START IX KEY IS NOT LESS THAN K.
           DISPLAY "START " ST.
           PERFORM UNTIL ST NOT = "00"
               READ IX NEXT AT END DISPLAY "END " ST
               NOT AT END DISPLAY "SEQ " R
           END-PERFORM.
           MOVE "D" TO K.
           START IX KEY IS LESS THAN K.
           READ IX PREVIOUS.
           DISPLAY "PREVIOUS " R " " ST.
           MOVE "ZZZ" TO K.
           START IX KEY > K INVALID KEY DISPLAY "NO START " ST.
           CLOSE IX.
           STOP RUN.
