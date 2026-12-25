       IDENTIFICATION DIVISION.
       PROGRAM-ID. STRINGS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "STRINGS" FILE STATUS IS S.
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
      * STRING changes only part of its item (p. 461 of the Language
      * Reference of 6.4): all it uses is checked, the sending items too.
           STRING "X" DELIMITED BY SIZE INTO V.
           DISPLAY V "|".
           MOVE R TO T.
           DISPLAY T "|".
           STRING R DELIMITED BY SIZE INTO V.
           DISPLAY "NOT HERE".
           STOP RUN.
