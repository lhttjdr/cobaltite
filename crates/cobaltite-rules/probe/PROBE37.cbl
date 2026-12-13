       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE37.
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
       01  L PIC 9(4) VALUE 9.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           IF S NOT = '00'
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
               STOP RUN.
           DISPLAY 'RULE run.files.too-large-length started'.
           MOVE 'ABCD' TO R.
           WRITE R.
           IF S = '44'
               DISPLAY 'RULE run.files.too-large-length error'
           ELSE IF S NOT = '00'
               DISPLAY 'RULE run.files.too-large-length other'
           ELSE
               CLOSE F
               OPEN INPUT F
               READ F AT END MOVE 0 TO L END-READ
               IF L = 4 AND R = 'ABCD'
                   DISPLAY 'RULE run.files.too-large-length cut'
               ELSE
                   DISPLAY 'RULE run.files.too-large-length other'.
           CLOSE F.
           STOP RUN.
