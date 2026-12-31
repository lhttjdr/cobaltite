       IDENTIFICATION DIVISION.
       PROGRAM-ID. RELMAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "RELEASED" FILE STATUS IS S.
           SELECT W ASSIGN TO "w".
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       SD W.
       01 SR.
          05 SK PIC X(3).
          05 SREST PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       PROCEDURE DIVISION.
       M SECTION.
       M1.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           SORT W ASCENDING KEY SK
               INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE.
           STOP RUN.
       GIVE SECTION.
       G1.
           OPEN INPUT F.
           READ F.
           RELEASE SR FROM R(1:3).
      * RELEASE ... FROM is a MOVE and then the RELEASE ("RELEASE
      * statement", p. 430 of 6.4): SR gets what is undefined of R,
      * and the RELEASE uses SR.
           RELEASE SR FROM R.
           DISPLAY "NOT HERE".
           CLOSE F.
       TAKE SECTION.
       T1.
           RETURN W AT END DISPLAY "NONE"
               NOT AT END DISPLAY SR "|"
           END-RETURN.
