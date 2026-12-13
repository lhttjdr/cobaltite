       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE23.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  S PIC X(6) VALUE '5ABCDE'.
       01  G.
           05  N PIC 9.
           05  T PIC X OCCURS 1 TO 5 DEPENDING ON N.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 5 TO N.
           MOVE ALL '.' TO G.
           MOVE 1 TO N.
           UNSTRING S DELIMITED BY '#' INTO G.
           MOVE 5 TO N.
           IF T (5) = 'E'
               DISPLAY 'RULE run.whole-groups if-changed'
           ELSE IF T (1) = 'A' AND T (2) = '.'
               DISPLAY 'RULE run.whole-groups only-for-move'
           ELSE
               DISPLAY 'RULE run.whole-groups other'.
           STOP RUN.
