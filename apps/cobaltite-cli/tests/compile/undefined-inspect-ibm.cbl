       IDENTIFICATION DIVISION.
       PROGRAM-ID. INSPECTS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "INSPECTS" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(6).
       01 T PIC X(3).
       01 V PIC X(6) VALUE "------".
       01 N PIC 99 VALUE 0.
       01 GL PIC X(6) GLOBAL.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * INSPECT checks all it uses, the inspected item too: using
      * undefined bytes is the error ("READ statement notes" of 6.4).
           INSPECT V REPLACING ALL "-" BY "+".
           DISPLAY V "|".
           INSPECT R TALLYING N FOR ALL "A".
           DISPLAY "NOT HERE".
           STOP RUN.
