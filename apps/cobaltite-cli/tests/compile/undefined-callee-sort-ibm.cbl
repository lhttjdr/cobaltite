       IDENTIFICATION DIVISION.
       PROGRAM-ID. SMAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "SORTED" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
           CALL "SSUB".
           DISPLAY R(1:3) "|".
      * SSUB, without such a file, forgets no marks with its SORT: the
      * rest of R stays undefined ("READ statement notes" of 6.4).
           DISPLAY R.
           DISPLAY "NOT HERE".
           STOP RUN.
       END PROGRAM SMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SSUB.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT W ASSIGN TO "w".
       DATA DIVISION.
       FILE SECTION.
       SD W.
       01 SR.
          05 SK PIC X(3).
       PROCEDURE DIVISION.
       M SECTION.
       M1.
           SORT W ASCENDING KEY SK
               INPUT PROCEDURE GIVE OUTPUT PROCEDURE TAKE.
           GOBACK.
       GIVE SECTION.
       G1.
           RELEASE SR FROM "XYZ".
       TAKE SECTION.
       T1.
           RETURN W AT END DISPLAY "NONE"
               NOT AT END DISPLAY SR
           END-RETURN.
       END PROGRAM SSUB.
