       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNDEFINED.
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
       01 T PIC X(3).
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
      * The bytes after the record are undefined, and using them is an
      * error: "READ statement notes" in the Language Reference of 6.4.
           MOVE R(1:3) TO W.
           DISPLAY W "|".
      * A MOVE to a shorter item does not use what is truncated on the
      * right: pp. 403 and 405 of the Language Reference of 6.4.
           MOVE G TO T.
           DISPLAY T "|".
           IF R(1:1) = "A" OR G2 = 0
               DISPLAY "FIRST"
           END-IF.
           ADD G2 TO N.
           DISPLAY "NOT HERE".
           STOP RUN.
