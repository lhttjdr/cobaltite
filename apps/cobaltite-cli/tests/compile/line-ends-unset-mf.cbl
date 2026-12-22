       IDENTIFICATION DIVISION.
       PROGRAM-ID. LINE-ENDS-UNSET-MF.
      * Without the platform in the rules, a line of a LINE SEQUENTIAL
      * file is not written: it ends with x"0D0A" on Windows and with
      * x"0A" on UNIX (BKFHFHORGSS005). Compiled as with run: the
      * program ends, and the text tells how to set the platform.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'ends.txt' ORGANIZATION LINE SEQUENTIAL
               FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           DISPLAY 'BEFORE'
           OPEN OUTPUT F
           MOVE 'AB' TO R
           WRITE R
           DISPLAY 'NOT HERE'
           CLOSE F
           STOP RUN.
