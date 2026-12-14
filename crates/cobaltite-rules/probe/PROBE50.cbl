       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE50.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEX1'
               ORGANIZATION IS INDEXED
               RECORD KEY IS K
               FILE STATUS IS S.
           SELECT G ASSIGN TO 'PROBEX2'
               ORGANIZATION IS INDEXED
               RECORD KEY IS L
               FILE STATUS IS S.
       I-O-CONTROL.
           SAME AREA FOR F G.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R.
           05  K PIC X(2).
           05  FILLER PIC X(2).
       FD  G.
       01  Q.
           05  L PIC X(2).
           05  FILLER PIC X(2).
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           IF S NOT = '00'
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
               STOP RUN.
           MOVE 'ABCD' TO R.
           IF Q = 'ABCD'
               DISPLAY 'RULE run.files.same-area record-area-if-keyed'
           ELSE
               DISPLAY 'RULE run.files.same-area no-effect'.
           CLOSE F.
           STOP RUN.
