       IDENTIFICATION DIVISION.
       PROGRAM-ID. NMAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "NESTED" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F IS GLOBAL RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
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
      * NINNER uses R as its own without checking it, so the CALL uses
      * the record ("READ statement notes" of 6.4).
           CALL "NINNER".
           DISPLAY "NOT HERE".
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NINNER.
       PROCEDURE DIVISION.
           DISPLAY R "|".
           GOBACK.
       END PROGRAM NINNER.
       END PROGRAM NMAIN.
