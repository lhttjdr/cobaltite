       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE20.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  X PIC X(4).
       01  T PIC X(20).
       01  N PIC 99 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE LENGTH OF X TO T.
           INSPECT T TALLYING N FOR CHARACTERS BEFORE INITIAL SPACE.
           IF N = 1
               DISPLAY 'RULE run.length-digits as-needed'
           ELSE
               DISPLAY 'RULE run.length-digits ' N.
           STOP RUN.
