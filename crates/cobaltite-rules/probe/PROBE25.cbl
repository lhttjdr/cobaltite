       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE25.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  T PIC X(2) VALUE 'AB'.
       01  M PIC 9 VALUE 0.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           INSPECT T TALLYING M FOR ALL 'B' N FOR ALL 'AB'.
           IF M = 0 AND N = 1
               DISPLAY 'RULE run.inspect by-position'
           ELSE IF M = 1 AND N = 0
               DISPLAY 'RULE run.inspect by-phrase'
           ELSE
               DISPLAY 'RULE run.inspect other'.
           STOP RUN.
