       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE35.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD  F RECORD IS VARYING IN SIZE FROM 1 TO 4 CHARACTERS
               DEPENDING ON L.
       01  R PIC X(4).
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  L PIC 9(4) VALUE 2.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           MOVE 'AB' TO R.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           IF S = '00'
               MOVE 'WXYZ' TO R
               READ F AT END MOVE '10' TO S.
           IF S NOT = '00'
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
           ELSE IF R = 'ABYZ'
               DISPLAY 'RULE run.files.rest-of-area kept'
           ELSE IF R = 'AB  '
               DISPLAY 'RULE run.files.rest-of-area spaces'
           ELSE
               DISPLAY 'RULE run.files.rest-of-area other'.
           STOP RUN.
