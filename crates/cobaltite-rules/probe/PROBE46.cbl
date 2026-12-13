       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE46.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  G.
           05  N PIC S9(3) SIGN IS LEADING SEPARATE.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           IF G = '+000'
               DISPLAY 'RULE run.separate-signs-without-value zero'
           ELSE
               DISPLAY 'RULE run.separate-signs-without-value as-others'.
           STOP RUN.
