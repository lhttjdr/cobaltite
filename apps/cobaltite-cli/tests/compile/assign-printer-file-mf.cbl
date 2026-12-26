      $SET ASSIGN-PRINTER"Out.prt" PRINT-EXT"PRN"
      * ASSIGN TO PRINTER without the name of a file writes to the
      * file which the directive names (HRCDRHCDIR1E), without the
      * extension of PRINT-EXT (HRCDRHCDIR58). Of several names in
      * the clause the first counts (HRLHLHPDF209).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT PRTOUT ASSIGN TO PRINTER.
           SELECT PRTTWO ASSIGN TO PRINTER "first.prt" "second.prt".
       DATA DIVISION.
       FILE SECTION.
       FD PRTOUT.
       01 R0 PIC X(4).
       FD PRTTWO.
       01 R1 PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT PRTOUT
           MOVE "AB" TO R0 WRITE R0
           CLOSE PRTOUT
           OPEN OUTPUT PRTTWO
           MOVE "AB" TO R1 WRITE R1
           CLOSE PRTTWO
           DISPLAY "WRITTEN"
           STOP RUN.
