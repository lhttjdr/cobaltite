      $SET PRINT-EXT"PRN"
      * ASSIGN TO PRINTER without the name of a file on UNIX, with
      * NOASSIGN-PRINTER, the default: the file LPT1 (15.2.3 of
      * prdevc, Server Express 2.0), which dd_LPT1 maps
      * (BKCGCGRMCIS002F004). PRINT-EXT does nothing for it
      * (HRCDRHCDIR58).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT PRTOUT ASSIGN TO PRINTER.
       DATA DIVISION.
       FILE SECTION.
       FD PRTOUT.
       01 R0 PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT PRTOUT
           MOVE "AB" TO R0 WRITE R0
           CLOSE PRTOUT
           DISPLAY "WRITTEN"
           STOP RUN.
