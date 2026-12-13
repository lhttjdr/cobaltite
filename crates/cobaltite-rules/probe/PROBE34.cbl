       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE34.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
           SELECT B ASSIGN TO 'PROBEF1' FILE STATUS IS SB.
       DATA DIVISION.
       FILE SECTION.
       FD  F RECORD IS VARYING IN SIZE FROM 1 TO 9 CHARACTERS
               DEPENDING ON L.
       01  R PIC X(9).
       FD  B.
       01  RB PIC X.
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  SB PIC XX VALUE SPACES.
       01  L PIC 9(4) VALUE 3.
       01  W.
           05  W1 PIC X VALUE LOW-VALUES.
           05  W2 PIC X VALUE LOW-VALUES.
       01  WN REDEFINES W PIC 9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           MOVE 'ABC' TO R.
           WRITE R.
           CLOSE F.
           OPEN INPUT B.
           IF SB = '00'
               READ B AT END MOVE SPACE TO RB.
           IF SB = '00'
               READ B AT END MOVE SPACE TO RB.
           IF SB NOT = '00'
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' SB
           ELSE
               MOVE RB TO W2
               IF WN = 3
                   DISPLAY 'RULE run.files.length-of-record alone'
               ELSE IF WN = 7
                   DISPLAY
                       'RULE run.files.length-of-record with-header'
               ELSE
                   DISPLAY 'RULE run.files.length-of-record other'.
           STOP RUN.
