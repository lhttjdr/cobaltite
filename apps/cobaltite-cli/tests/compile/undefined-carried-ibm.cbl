       IDENTIFICATION DIVISION.
       PROGRAM-ID. CARRIED.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "CARRIED" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
          05 R1 PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(6).
       01 J PIC X(8) JUSTIFIED RIGHT.
       01 N PIC 9(6).
       01 TB.
          05 TE PIC X(6) OCCURS 2.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
           DISPLAY S " " L " " R(1:L).
      * A MOVE of characters carries what READ left undefined to the
      * receiving item; only a later use of it is an error: pp. 174,
      * 198, 403 and 405 of the Language Reference of 6.4.
           MOVE R TO W.
           DISPLAY W(1:3) "|".
           MOVE R TO J.
           DISPLAY J(1:5) "|".
           MOVE R TO N.
           MOVE "XYZ" TO W(4:3).
           DISPLAY W "|".
           MOVE ALL "-" TO TB.
           MOVE R TO W.
           MOVE W TO TE(2).
           DISPLAY TE(2)(1:3) "|" TE(1) "|".
           DISPLAY TE(2).
           DISPLAY "NOT HERE".
           STOP RUN.
