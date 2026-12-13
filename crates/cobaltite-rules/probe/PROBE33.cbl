       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE33.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO PROBE-PROBEF1 FILE STATUS IS S.
           SELECT A ASSIGN TO 'PROBEF1' FILE STATUS IS SA.
           SELECT B ASSIGN TO 'PROBEF2' FILE STATUS IS SB.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R PIC X(4).
       FD  A.
       01  RA PIC X(4).
       FD  B.
       01  RB PIC X(4).
       WORKING-STORAGE SECTION.
       01  PROBE-PROBEF1 PIC X(8) VALUE 'PROBEF2'.
       01  S PIC XX VALUE SPACES.
       01  SA PIC XX VALUE SPACES.
       01  SB PIC XX VALUE SPACES.
       01  XA PIC X(4) VALUE SPACES.
       01  XB PIC X(4) VALUE SPACES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT A.
           MOVE 'OLD1' TO RA.
           WRITE RA.
           CLOSE A.
           OPEN OUTPUT B.
           MOVE 'OLD2' TO RB.
           WRITE RB.
           CLOSE B.
           OPEN OUTPUT F.
           IF S = '00'
               MOVE 'NEW ' TO R
               WRITE R
               CLOSE F.
           OPEN INPUT A.
           READ A INTO XA AT END MOVE SPACES TO XA.
           CLOSE A.
           OPEN INPUT B.
           READ B INTO XB AT END MOVE SPACES TO XB.
           CLOSE B.
           IF SA NOT = '00' OR SB NOT = '00'
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' SA SB
           ELSE IF XA = 'OLD1' AND XB = 'NEW '
               DISPLAY 'RULE run.files.assigned-name item-or-name'
           ELSE IF XA = 'NEW ' AND XB = 'OLD2'
               DISPLAY
                   'RULE run.files.assigned-name after-last-hyphen'
           ELSE
               DISPLAY 'RULE run.files.assigned-name other'.
           STOP RUN.
