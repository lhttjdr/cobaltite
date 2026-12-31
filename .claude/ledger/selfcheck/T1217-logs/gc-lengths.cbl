       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R8 PIC X(8).
       01 R PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABCDEFGH" TO R8.
           WRITE R.
           MOVE "BB" TO R.
           WRITE R AFTER 1.
           MOVE "ABCDEFGH" TO R8.
           WRITE R8.
           MOVE "CC" TO R.
           WRITE R.
           CLOSE F.
           STOP RUN.
