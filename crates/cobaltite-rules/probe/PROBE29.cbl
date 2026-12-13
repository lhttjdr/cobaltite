       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE29.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 8 TO SORT-RETURN.
           CALL 'INNER3'.
           MOVE 0 TO SORT-RETURN.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER3.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           IF SORT-RETURN = 8
               DISPLAY 'RULE run.sort.sort-return shared'
           ELSE
               DISPLAY 'RULE run.sort.sort-return own'.
           MOVE 0 TO SORT-RETURN.
           EXIT PROGRAM.
       END PROGRAM INNER3.
       END PROGRAM PROBE29.
