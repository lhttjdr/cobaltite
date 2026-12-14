       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE54.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
           SELECT B ASSIGN TO 'PROBEF1' FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD  F LINAGE IS 5 LINES.
       01  R PIC X(2).
       FD  B.
       01  RB PIC X.
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           MOVE 'AA' TO R.
           WRITE R AFTER ADVANCING 1 LINE.
           CLOSE F.
           OPEN INPUT B.
           IF S = '00'
               READ B AT END MOVE '10' TO S.
           IF S NOT = '00'
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
           ELSE IF RB = 'A'
               DISPLAY 'RULE run.files.lines-of-page whole'
           ELSE
               DISPLAY 'RULE run.files.lines-of-page by-advancing'.
           STOP RUN.
