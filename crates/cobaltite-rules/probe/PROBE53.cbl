       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE53.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CSP IS SAME-LINE.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
           SELECT G ASSIGN TO 'PROBEF2' FILE STATUS IS S.
           SELECT B ASSIGN TO 'PROBEF1' FILE STATUS IS SB.
           SELECT D ASSIGN TO 'PROBEF2' FILE STATUS IS ST.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R PIC X(2).
       FD  G.
       01  Q PIC X(2).
       FD  B.
       01  RB PIC X.
       FD  D.
       01  RT PIC X.
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  SB PIC XX VALUE SPACES.
       01  ST PIC XX VALUE SPACES.
       01  N PIC 9(2) VALUE 0.
       01  DIFFERENT PIC 9(2) VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           MOVE 'AA' TO R.
           WRITE R AFTER ADVANCING 1 LINE.
           MOVE 'BB' TO R.
           WRITE R AFTER ADVANCING SAME-LINE.
           CLOSE F.
           OPEN OUTPUT G.
           MOVE 'AA' TO Q.
           WRITE Q AFTER ADVANCING 1 LINE.
           MOVE 'BB' TO Q.
           WRITE Q AFTER ADVANCING PAGE.
           CLOSE G.
           OPEN INPUT B.
           OPEN INPUT D.
           IF SB = '00' AND ST = '00'
               PERFORM READ-PARAGRAPH 20 TIMES
               CLOSE B
               CLOSE D.
           IF N = 0
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' SB
           ELSE IF DIFFERENT = 0
               DISPLAY 'RULE run.files.advancing-names page'
           ELSE
               DISPLAY 'RULE run.files.advancing-names by-name'.
           STOP RUN.
       READ-PARAGRAPH.
           IF SB = '00'
               READ B AT END MOVE '10' TO SB.
           IF ST = '00'
               READ D AT END MOVE '10' TO ST.
           IF SB = '00' AND ST = '00'
               ADD 1 TO N
               IF RB NOT = RT
                   ADD 1 TO DIFFERENT.
           IF SB NOT = ST
               ADD 1 TO DIFFERENT.
