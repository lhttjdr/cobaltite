       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE64.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           IF N = 5 OR NOT >= 0 OR 0
               DISPLAY 'RULE run.abbreviated-not '
                   'before-simple-operators'
           ELSE
               DISPLAY 'RULE run.abbreviated-not before-any-operator'.
           STOP RUN.
