      * ASSIGN TO a word which the program does not declare: the
      * compiler makes it an item, PIC X(255), and the program
      * gives it its value before OPEN (HRLHLHPDF209;
      * BKFHFHNAMES005). The file-name of the SELECT itself is the
      * name of the file (HRCDRHCDIR1E).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT DATAF ASSIGN TO MADE-NAME.
           SELECT PRTOUT ASSIGN TO PRINTER PRT-NAME.
           SELECT OWNF ASSIGN TO OWNF.
       DATA DIVISION.
       FILE SECTION.
       FD DATAF.
       01 R0 PIC X(4).
       FD PRTOUT.
       01 R1 PIC X(4).
       FD OWNF.
       01 R2 PIC X(4).
       PROCEDURE DIVISION.
           MOVE "one.dat" TO MADE-NAME
           OPEN OUTPUT DATAF
           MOVE "AB" TO R0 WRITE R0
           CLOSE DATAF
           MOVE "two.dat" TO MADE-NAME
           OPEN OUTPUT DATAF
           MOVE "CD" TO R0 WRITE R0
           CLOSE DATAF
           MOVE "prt.txt" TO PRT-NAME
           OPEN OUTPUT PRTOUT
           MOVE "EF" TO R1 WRITE R1
           CLOSE PRTOUT
           OPEN OUTPUT OWNF
           MOVE "GH" TO R2 WRITE R2
           CLOSE OWNF
           DISPLAY "WRITTEN"
           STOP RUN.
