       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT OUT-FILE ASSIGN TO "REPORT".
           SELECT SEQ ASSIGN TO "DATA.SEQ"
               FILE STATUS IS ST.
           SELECT NONE ASSIGN TO "NOT-THERE"
               FILE STATUS IS ST.
       DATA DIVISION.
       FILE SECTION.
       FD OUT-FILE.
       01 LINE-OUT PIC X(20).
       FD NONE.
       01 NONE-REC PIC X.
       FD SEQ.
       01 REC PIC X(5).
       WORKING-STORAGE SECTION.
       01 ST PIC XX.
       01 I PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT SEQ.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
               MOVE I TO REC(1:1) REC(5:1)
               WRITE REC
           END-PERFORM.
           CLOSE SEQ.
           OPEN OUTPUT OUT-FILE.
           OPEN INPUT SEQ.
           DISPLAY "OPEN " ST.
           PERFORM UNTIL ST NOT = "00"
               READ SEQ
                   AT END DISPLAY "END " ST
                   NOT AT END
                       MOVE REC TO LINE-OUT
                       WRITE LINE-OUT AFTER ADVANCING 2 LINES
               END-READ
           END-PERFORM.
           MOVE "LAST" TO LINE-OUT.
           WRITE LINE-OUT BEFORE ADVANCING PAGE.
           CLOSE SEQ OUT-FILE.
           OPEN INPUT NONE.
           DISPLAY "NONE " ST.
           OPEN EXTEND SEQ.
           MOVE "XYZ" TO REC.
           WRITE REC.
           CLOSE SEQ.
           OPEN INPUT SEQ.
           READ SEQ.
           READ SEQ.
           READ SEQ.
           READ SEQ.
           DISPLAY REC " " ST.
           CLOSE SEQ.
           READ SEQ.
           DISPLAY "CLOSED " ST.
           STOP RUN.
