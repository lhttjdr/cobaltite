       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE26.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  X IS EXTERNAL PIC X(10).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 'ABCDEFGHIJ' TO X.
           DISPLAY 'RULE run.external-records started'.
           CALL 'INNER2'.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  X IS EXTERNAL PIC X(5).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           IF X = 'ABCDE'
               DISPLAY 'RULE run.external-records can-be-shorter'
           ELSE
               DISPLAY 'RULE run.external-records other'.
           EXIT PROGRAM.
       END PROGRAM INNER2.
       END PROGRAM PROBE26.
