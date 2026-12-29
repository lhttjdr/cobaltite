       IDENTIFICATION DIVISION.
       PROGRAM-ID. PLACES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "PLACES" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(6).
       01 T PIC X(3).
       01 N PIC 9(3) VALUE 0.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * The record is filled, so nothing of it is undefined. There is no
      * piece for the second item, and no room for the second text.
           MOVE "ABCDEF" TO R.
           MOVE "XY" TO S.
           UNSTRING S DELIMITED BY "," INTO W R(N:1).
           DISPLAY W "|" R "|".
           STRING "abcdef" R(N:1) DELIMITED BY SIZE INTO T
               ON OVERFLOW DISPLAY T "|"
           END-STRING.
           MOVE "a,b" TO T.
           UNSTRING T DELIMITED BY "," INTO W R(N:1).
           DISPLAY "NOT HERE".
           STOP RUN.
