       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE55.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
           SELECT B ASSIGN TO 'PROBEF1' FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD  F RECORD CONTAINS 40 CHARACTERS.
       01  R PIC X(2).
       FD  B.
       01  RB PIC X.
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  N PIC 9(3) VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           MOVE 'AA' TO R.
           WRITE R.
           CLOSE F.
           OPEN INPUT B.
           IF S = '00'
               PERFORM READ-PARAGRAPH 50 TIMES.
           IF N = 0
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
           ELSE IF N LESS THAN 40
               DISPLAY 'RULE run.files.record-contains longest'
           ELSE
               DISPLAY 'RULE run.files.record-contains all-records'.
           STOP RUN.
       READ-PARAGRAPH.
           IF S = '00'
               READ B AT END MOVE '10' TO S.
           IF S = '00'
               ADD 1 TO N.
