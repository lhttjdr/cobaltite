      * Of several names in an ASSIGN clause the first is that of
      * the file, and the others are documentary only; a data item
      * after PRINTER can be qualified (HRLHLHPDF209).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT DATLIT ASSIGN TO "a.txt" "b.txt"
               ORGANIZATION LINE SEQUENTIAL.
           SELECT DATITEM ASSIGN TO W "b.txt"
               ORGANIZATION LINE SEQUENTIAL.
           SELECT PRTQUAL ASSIGN TO PRINTER N OF G "b.txt".
       DATA DIVISION.
       FILE SECTION.
       FD DATLIT.
       01 R0 PIC X(4).
       FD DATITEM.
       01 R1 PIC X(4).
       FD PRTQUAL.
       01 R2 PIC X(4).
       WORKING-STORAGE SECTION.
       01 W PIC X(20) VALUE "item.txt".
       01 G.
          05 N PIC X(20) VALUE "n.prt".
       01 H.
          05 N PIC X(20) VALUE "h.prt".
       PROCEDURE DIVISION.
           OPEN OUTPUT DATLIT
           MOVE "AB" TO R0 WRITE R0
           CLOSE DATLIT
           OPEN OUTPUT DATITEM
           MOVE "AB" TO R1 WRITE R1
           CLOSE DATITEM
           OPEN OUTPUT PRTQUAL
           MOVE "AB" TO R2 WRITE R2
           CLOSE PRTQUAL
           DISPLAY "WRITTEN"
           STOP RUN.
