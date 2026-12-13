       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE36.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
           SELECT B ASSIGN TO 'PROBEF1' FILE STATUS IS SB.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R PIC X(2).
       FD  B.
       01  RB PIC X.
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  SB PIC XX VALUE SPACES.
       01  N PIC 9(2) VALUE 0.
       01  X PIC X(20) VALUE SPACES.
       01  T REDEFINES X.
           05  C PIC X OCCURS 20.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           MOVE 'AA' TO R.
           WRITE R AFTER ADVANCING 1 LINE.
           MOVE 'BB' TO R.
           WRITE R.
           MOVE 'CC' TO R.
           WRITE R AFTER ADVANCING 1 LINE.
           CLOSE F.
           OPEN INPUT B.
           IF SB = '00'
               PERFORM READ-PARAGRAPH 20 TIMES.
           IF N = 0
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' SB
           ELSE
               MOVE 0 TO N
               INSPECT X TALLYING N FOR ALL 'AABB'
               IF N = 1
                   DISPLAY
                   'RULE run.files.write-without-advancing same-line'
               ELSE
                   DISPLAY
                   'RULE run.files.write-without-advancing next-line'.
           STOP RUN.
       READ-PARAGRAPH.
           IF SB = '00'
               READ B AT END MOVE '10' TO SB.
           IF SB = '00'
               ADD 1 TO N
               MOVE RB TO C (N).
