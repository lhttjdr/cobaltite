       IDENTIFICATION DIVISION.
       PROGRAM-ID. RELATIVE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RF ASSIGN TO "DATA.REL"
               ORGANIZATION RELATIVE ACCESS RANDOM
               RELATIVE KEY IS N FILE STATUS IS ST.
           SELECT RS ASSIGN TO "DATA.REL"
               ORGANIZATION RELATIVE ACCESS SEQUENTIAL
               RELATIVE KEY IS M FILE STATUS IS ST.
       DATA DIVISION.
       FILE SECTION.
       FD RF.
       01 R PIC X(4).
       FD RS.
       01 S PIC X(4).
       WORKING-STORAGE SECTION.
       01 ST PIC XX.
       01 N PIC 99.
       01 M PIC 9(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT RF.
           PERFORM VARYING N FROM 2 BY 3 UNTIL N > 11
               MOVE N TO R
               WRITE R
           END-PERFORM.
           MOVE 5 TO N.
           WRITE R INVALID KEY DISPLAY "THERE " ST.
           CLOSE RF.
           OPEN I-O RF.
           MOVE 8 TO N.
           READ RF.
           DISPLAY "READ " R " " ST.
           MOVE "XX" TO R.
           REWRITE R.
           MOVE 5 TO N.
           DELETE RF.
           DISPLAY "DELETE " ST.
           MOVE 6 TO N.
           READ RF INVALID KEY DISPLAY "EMPTY " ST.
           CLOSE RF.
           OPEN INPUT RS.
           PERFORM UNTIL ST NOT = "00"
               READ RS AT END DISPLAY "END " ST
               NOT AT END DISPLAY M " " S
           END-PERFORM.
           CLOSE RS.
           OPEN EXTEND RS.
           MOVE "LAST" TO S.
           WRITE S.
           DISPLAY "EXTEND " M " " ST.
           CLOSE RS.
           STOP RUN.
