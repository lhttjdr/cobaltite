       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE60.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  G.
           05  N PIC S9(4) COMP-5 VALUE 258.
       01  H REDEFINES G.
           05  F PIC X.
           05  L PIC X.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           IF F = X'01' AND L = X'02'
               DISPLAY 'RULE run.byte-order big-endian'
           ELSE IF F = X'02' AND L = X'01'
               DISPLAY 'RULE run.byte-order little-endian'
           ELSE
               DISPLAY 'RULE run.byte-order other'.
           STOP RUN.
