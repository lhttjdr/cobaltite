       IDENTIFICATION DIVISION.
       PROGRAM-ID. GMAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "GREAD".
       DATA DIVISION.
       FILE SECTION.
       FD F IS GLOBAL RECORD VARYING FROM 3 TO 6.
       01 R PIC X(6).
       01 R3 PIC X(3).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABCDEF" TO R.
           WRITE R.
           WRITE R3.
           CLOSE F.
           OPEN INPUT F.
           CALL "GINNER".
           DISPLAY "NOT HERE".
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GINNER.
       PROCEDURE DIVISION.
      * The first record fills the area; the second is shorter, and its
      * rest is not followed in a contained program ("READ statement
      * notes" of 6.4): that READ ends the run.
           READ F.
           DISPLAY R "|".
           READ F.
           DISPLAY R "|".
           GOBACK.
       END PROGRAM GINNER.
       END PROGRAM GMAIN.
