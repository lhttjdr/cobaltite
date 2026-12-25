       IDENTIFICATION DIVISION.
       PROGRAM-ID. ACCEPTED.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "ACCEPTED" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(6).
       01 V PIC X(6).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * ACCEPT and STRING forget only the marks of what they change, so
      * what MOVE carried to W stays undefined ("READ statement notes"
      * and p. 403 of the Language Reference of 6.4).
           MOVE R TO W V.
           STRING "abcdef" DELIMITED BY SIZE INTO V.
           DISPLAY V "|".
           ACCEPT S FROM DATE.
           DISPLAY W(1:3) "|".
           DISPLAY W.
           DISPLAY "NOT HERE".
           STOP RUN.
