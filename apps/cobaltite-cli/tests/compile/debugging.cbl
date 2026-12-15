       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEBUGGING.
      * USE FOR DEBUGGING with the switch on: on procedures, on an item
      * in a table, and on a file, and what the conditions about the
      * last statement are after a section for debugging.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SOURCE-COMPUTER. X WITH DEBUGGING MODE.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "debug.dat" ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC 99 OCCURS 3.
       01 I PIC 9 VALUE 2.
       01 N PIC 99 VALUE 0.
       01 S PIC 9 VALUE 9.
       PROCEDURE DIVISION.
       DECLARATIVES.
       DP SECTION.
           USE FOR DEBUGGING ON P1 P2.
       DP1.
           DISPLAY "P " DEBUG-LINE "|" DEBUG-NAME (1:4) "|"
               DEBUG-CONTENTS (1:13) "|".
           ADD 1 TO N.
       DE SECTION.
           USE FOR DEBUGGING ON ALL REFERENCES OF E.
       DE1.
           DISPLAY "E " DEBUG-LINE "|" DEBUG-NAME (1:4) "|"
               DEBUG-SUB-1 "|" DEBUG-CONTENTS (1:2) "|".
       DF SECTION.
           USE FOR DEBUGGING ON F.
       DF1.
           DISPLAY "F " DEBUG-LINE "|" DEBUG-NAME (1:4) "|"
               DEBUG-CONTENTS (1:4) "|".
      * Its own failure does not change what the READ had.
           ADD 99 TO S ON SIZE ERROR DISPLAY "SIZE".
       END DECLARATIVES.
       MAIN SECTION.
       M1.
           PERFORM P1.
           MOVE 7 TO E (I).
           ADD 1 TO E (3).
           OPEN OUTPUT F.
           MOVE "AB" TO R.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F AT END DISPLAY "END" NOT AT END DISPLAY "READ " R.
           READ F AT END DISPLAY "END" NOT AT END DISPLAY "READ " R.
           CLOSE F.
           PERFORM P1 THRU P2 2 TIMES.
           DISPLAY "N " N.
           STOP RUN.
       P1.
           CONTINUE.
       P2.
           DISPLAY "P2".
