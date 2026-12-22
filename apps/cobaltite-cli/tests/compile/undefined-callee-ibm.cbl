       IDENTIFICATION DIVISION.
       PROGRAM-ID. KMAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "KEPT" FILE STATUS IS S.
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
           CALL "KSUB".
           DISPLAY R(1:3) "|".
      * STRING in KSUB forgets only the marks of its own storage: the
      * rest of R stays undefined ("READ statement notes" of 6.4).
           DISPLAY R.
           DISPLAY "NOT HERE".
           STOP RUN.
       END PROGRAM KMAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. KSUB.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT G ASSIGN TO "KEPTSUB" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD G RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 GR PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(6).
       PROCEDURE DIVISION.
           STRING "X" DELIMITED BY SIZE INTO W.
           DISPLAY "DONE".
           GOBACK.
       END PROGRAM KSUB.
