       IDENTIFICATION DIVISION.
       PROGRAM-ID. AMAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "AFTER" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(3) VALUE "XYZ".
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * Only the marks of the arguments are forgotten after a CALL: the
      * rest of the record stays undefined ("READ statement notes").
           CALL "ASUB" USING R(1:3).
           CALL "ASUB" USING BY CONTENT R(1:3).
           CALL "ASUB" USING W.
           DISPLAY R(1:3) "|" W "|".
           DISPLAY R.
           DISPLAY "NOT HERE".
           STOP RUN.
       END PROGRAM AMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(3).
       PROCEDURE DIVISION USING K.
           DISPLAY "CALLED " K.
           GOBACK.
       END PROGRAM ASUB.
