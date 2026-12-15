       IDENTIFICATION DIVISION.
       PROGRAM-ID. FORGOTTEN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "RECORDS" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       01 G.
          05 G1 PIC X(3).
          05 G2 PIC 9(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(6).
       01 N PIC 9(3) VALUE 1.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           MOVE "DEFGHI" TO R.
           MOVE 6 TO L.
           WRITE R.
           CLOSE F.
           OPEN I-O F.
           READ F.
           DISPLAY S " " L " " R(1:L).
      * After a statement which is not followed, such as ACCEPT and
      * STRING, nothing is known to be undefined.
           ACCEPT S FROM DATE.
           DISPLAY R(4:3) "|".
           CLOSE F.
           OPEN INPUT F.
           READ F.
           STRING "x" DELIMITED BY SIZE INTO W.
           MOVE G TO W.
           DISPLAY W "|".
           CLOSE F.
           OPEN INPUT F.
           READ F.
           MOVE 6 TO L.
           WRITE R.
           DISPLAY "NOT HERE".
           STOP RUN.
