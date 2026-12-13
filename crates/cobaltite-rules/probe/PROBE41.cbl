       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE41.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT PROBEXT ASSIGN TO 'PROBEF1'.
       DATA DIVISION.
       FILE SECTION.
       FD  PROBEXT IS EXTERNAL.
       01  R PIC X(4).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 'ABCD' TO R.
           CALL 'INNER5'.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER5.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT probext ASSIGN TO 'PROBEF1'.
       DATA DIVISION.
       FILE SECTION.
       FD  probext IS EXTERNAL.
       01  R PIC X(4).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           IF R = 'ABCD'
               DISPLAY 'RULE run.files.external-names any-case'
           ELSE
               DISPLAY 'RULE run.files.external-names same-case'.
           EXIT PROGRAM.
       END PROGRAM INNER5.
       END PROGRAM PROBE41.
