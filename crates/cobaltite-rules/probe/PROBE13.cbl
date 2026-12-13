       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE13.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(5).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           COMPUTE N = 2 / 3 * 300.
           IF N = 0
               DISPLAY 'RULE run.arithmetic limited'
           ELSE IF N = 199 OR 200
               DISPLAY 'RULE run.arithmetic exact'
           ELSE
               DISPLAY 'RULE run.arithmetic other'.
           STOP RUN.
