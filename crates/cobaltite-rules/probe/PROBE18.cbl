       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE18.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(38) VALUE 1.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           ADD 1 TO N.
           IF N = 2
               DISPLAY 'RULE run.max-digits 38'.
           STOP RUN.
