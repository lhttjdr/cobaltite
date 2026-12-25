       IDENTIFICATION DIVISION.
       PROGRAM-ID. PMAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "PASSED" FILE STATUS IS S.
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
      * A CALL uses its arguments ("CALL statement", pp. 320 and 321 of
      * 6.4): passing bytes which READ left undefined is the error.
           CALL "PSUB" USING R.
           DISPLAY "NOT HERE".
           STOP RUN.
       END PROGRAM PMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PSUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(3).
       PROCEDURE DIVISION USING K.
           DISPLAY "CALLED " K.
           GOBACK.
       END PROGRAM PSUB.
