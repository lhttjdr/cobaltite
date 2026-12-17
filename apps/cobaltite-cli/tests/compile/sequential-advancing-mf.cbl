      $SET SEQUENTIAL"ADVANCING"
      * A sequential file is a line advancing file (HRCDRHCDIR5X,
      * HRLHLHPDF209; fhorgs of Net Express 3.1).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "printed.txt".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "AB" TO R WRITE R
           MOVE "C" TO R WRITE R AFTER 2
           MOVE " D" TO R WRITE R BEFORE 1
           MOVE "E" TO R WRITE R AFTER PAGE
           WRITE R BEFORE PAGE
           WRITE R AFTER 0
           CLOSE F
           OPEN EXTEND F
           MOVE "F" TO R WRITE R
           CLOSE F
           STOP RUN.
