       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE15.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  G.
           05  X PIC X(3).
           05  N PIC 9(3).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           IF G = LOW-VALUES
               DISPLAY 'RULE run.data-without-value low-values'
           ELSE IF G = '   000'
               DISPLAY 'RULE run.data-without-value initialized'
           ELSE IF G = SPACES
               DISPLAY 'RULE run.data-without-value spaces'
           ELSE
               DISPLAY 'RULE run.data-without-value other'.
           STOP RUN.
