       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE32.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  G VALUE 'ZZZ'.
           05  N PIC 9(3).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           ACCEPT N.
           IF G = 'ZZZ' OR SPACES OR '000'
               DISPLAY 'NOT MEASURED, THE INPUT HAS TO BE 5'
           ELSE IF G = '005'
               DISPLAY 'RULE run.accept numbers'
           ELSE IF G = '5  '
               DISPLAY 'RULE run.accept characters'
           ELSE
               DISPLAY 'RULE run.accept other'.
           STOP RUN.
