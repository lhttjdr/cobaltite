       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE17.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(31) VALUE 1.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           ADD 1 TO N.
           IF N = 2
               DISPLAY 'RULE run.max-digits 31'.
           STOP RUN.
