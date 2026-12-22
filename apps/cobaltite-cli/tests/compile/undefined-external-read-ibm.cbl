       IDENTIFICATION DIVISION.
       PROGRAM-ID. XMAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "XREAD".
       DATA DIVISION.
       FILE SECTION.
       FD F IS EXTERNAL RECORD VARYING FROM 3 TO 6.
       01 R PIC X(6).
       01 R3 PIC X(3).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABCDEF" TO R.
           WRITE R.
           WRITE R3.
           CLOSE F.
           OPEN INPUT F.
      * The second record is shorter, and the rest of an EXTERNAL
      * record area is not followed ("READ statement notes" of 6.4).
           READ F.
           DISPLAY R "|".
           READ F.
           DISPLAY "NOT HERE".
           STOP RUN.
