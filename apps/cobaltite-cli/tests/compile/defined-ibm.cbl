       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEFINED.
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
      * What is put after the record is defined.
           MOVE "XY" TO R(4:2).
           MOVE R(1:5) TO W.
           DISPLAY W "|".
           MOVE "Z" TO R(6:1).
           DISPLAY R "|".
           MOVE 3 TO L.
           REWRITE R.
           DISPLAY S.
           READ F.
           DISPLAY S " " L " " R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
           MOVE 7 TO G2.
           ADD G2 TO N.
           DISPLAY G " " N.
           IF R(1:1) = "B" OR G2 = 7
               DISPLAY "YES"
           END-IF.
           READ F.
           READ F.
           CLOSE F.
           OPEN INPUT F.
           READ F.
           INITIALIZE G.
           DISPLAY G "|".
           CLOSE F.
           STOP RUN.
