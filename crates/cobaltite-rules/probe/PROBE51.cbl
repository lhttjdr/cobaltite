       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE51.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  B PIC S9(4) COMP.
       01  D PIC S9(8).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 20000 TO D.
           MOVE D TO B.
           MOVE B TO D.
           IF D = 20000
               DISPLAY 'RULE run.binary bytes'
           ELSE IF D = 0
               DISPLAY 'RULE run.binary picture'
           ELSE
               DISPLAY 'RULE run.binary other'.
           STOP RUN.
