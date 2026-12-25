      $SET ASSIGN-PRINTER()
      * ASSIGN TO PRINTER without the name of a file: the file has
      * the name of its SELECT (HRCDRHCDIR1E), which dd_ can map
      * (BKCGCGRMCIS002F004), with the extension of PRINT-EXT for the
      * clauses after it (HRCDRHCDIR58); a name in the clause wins.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT PRTOUT ASSIGN TO PRINTER.
           SELECT REDIR ASSIGN TO PRINTER.
           SELECT PRTLIT ASSIGN TO PRINTER "prseq.dat".
      $SET PRINT-EXT"PRN"
           SELECT PRT-EXT ASSIGN TO PRINTER.
       DATA DIVISION.
       FILE SECTION.
       FD PRTOUT.
       01 R0 PIC X(4).
       FD REDIR.
       01 R1 PIC X(4).
       FD PRTLIT.
       01 R2 PIC X(4).
       FD PRT-EXT.
       01 R3 PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT PRTOUT
           MOVE "AB" TO R0 WRITE R0
           CLOSE PRTOUT
           OPEN OUTPUT REDIR
           MOVE "AB" TO R1 WRITE R1
           CLOSE REDIR
           OPEN OUTPUT PRTLIT
           MOVE "AB" TO R2 WRITE R2
           CLOSE PRTLIT
           OPEN OUTPUT PRT-EXT
           MOVE "AB" TO R3 WRITE R3
           CLOSE PRT-EXT
           DISPLAY "WRITTEN"
           STOP RUN.
