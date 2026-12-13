       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE14.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(5) VALUE 7.
       01  Z PIC 9(5) VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           DISPLAY 'RULE run.division-by-zero started'.
           COMPUTE N = 5 / Z.
           IF N = 7
               DISPLAY 'RULE run.division-by-zero ignored'
           ELSE
               DISPLAY 'RULE run.division-by-zero other'.
           STOP RUN.
