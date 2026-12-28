       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETREAD.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "SETREAD" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 8 DEPENDING ON L.
       01 R PIC X(8).
       01 G.
          05 G1 PIC X(4).
          05 FP POINTER.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(6).
       01 P POINTER.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * SET fills its pointer, and takes the address from the other one
      * ("SET statement", format 5, p. 443 of the Language Reference of
      * 6.4), which READ left undefined ("READ statement notes").
           SET FP TO ADDRESS OF W.
           SET P TO FP.
           IF P = ADDRESS OF W DISPLAY "SAME" END-IF.
           READ F AT END DISPLAY "END" END-READ.
           CLOSE F.
           OPEN INPUT F.
           READ F.
           SET P TO FP.
           DISPLAY "NOT HERE".
           STOP RUN.
