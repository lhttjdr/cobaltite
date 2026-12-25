      $SET ASSIGN-PRINTER()
      * No page tells the case of the letters of the name taken from
      * the SELECT (HRCDRHCDIR1E): the point UFI016, accepted here.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT PrtOut ASSIGN TO PRINTER.
       DATA DIVISION.
       FILE SECTION.
       FD PrtOut.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT PrtOut
           MOVE "AB" TO R WRITE R
           CLOSE PrtOut
           DISPLAY "WRITTEN"
           STOP RUN.
