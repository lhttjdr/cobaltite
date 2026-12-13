       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE24.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           CALL 'INNER1'.
           CALL 'inner1'
               ON EXCEPTION
                   MOVE 1 TO N
           END-CALL.
           IF N = 1
               DISPLAY 'RULE run.program-names same-case'
           ELSE
               DISPLAY 'RULE run.program-names any-case'.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER1.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           CONTINUE.
           EXIT PROGRAM.
       END PROGRAM INNER1.
       END PROGRAM PROBE24.
