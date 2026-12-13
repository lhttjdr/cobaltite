       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE42.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD  F IS EXTERNAL.
       01  R PIC X(4).
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           CALL 'INNER6'.
           MOVE 'ABCD' TO R.
           WRITE R.
           IF S NOT = '00'
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
               STOP RUN.
           CANCEL 'INNER6'.
           WRITE R.
           IF S = '00'
               DISPLAY 'RULE run.files.external-after-cancel open'
               CLOSE F
           ELSE IF S = '48'
               DISPLAY 'RULE run.files.external-after-cancel closed'
           ELSE
               DISPLAY 'RULE run.files.external-after-cancel other'.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER6.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD  F IS EXTERNAL.
       01  R PIC X(4).
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE SPACES TO R.
           EXIT PROGRAM.
       END PROGRAM INNER6.
       END PROGRAM PROBE42.
