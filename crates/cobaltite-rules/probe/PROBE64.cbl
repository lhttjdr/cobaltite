       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE64.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEN4' FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD  F RECORD IS VARYING IN SIZE FROM 2 TO 6 CHARACTERS.
       01  R PIC 9(4).
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  N PIC 9(6) VALUE 0.
       01  X REDEFINES N PIC X(6).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           IF S NOT = '00'
               DISPLAY 'NOT MEASURED ' S
               STOP RUN.
           MOVE 1234 TO R.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F INTO N.
           IF X = '001234'
               DISPLAY 'RULE run.files.into-with-varying move'
           ELSE IF X = '1234  '
               DISPLAY 'RULE run.files.into-with-varying group'
           ELSE
               DISPLAY 'RULE run.files.into-with-varying other'.
           CLOSE F.
           STOP RUN.
