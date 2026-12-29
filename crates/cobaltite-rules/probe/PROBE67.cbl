       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE67.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9 VALUE 5.
       01  T.
           03  E PIC 9 OCCURS 1 TO 5 TIMES DEPENDING ON N.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE '12345' TO T.
           MOVE 2 TO N.
           INITIALIZE T.
           MOVE 5 TO N.
           IF T = '00345'
               DISPLAY 'RULE run.initialize-depending as-receiver'
           ELSE IF T = '00000'
               DISPLAY 'RULE run.initialize-depending all'
           ELSE
               DISPLAY 'RULE run.initialize-depending other'.
           STOP RUN.
