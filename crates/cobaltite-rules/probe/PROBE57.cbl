       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE57.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
           SELECT B ASSIGN TO 'PROBEF1' FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD  F REPORT IS R.
       FD  B.
       01  RB PIC X.
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  N PIC 9(3) VALUE 0.
       01  P PIC 9(3) VALUE 0.
       01  T PIC 9(3) VALUE 0.
       01  A PIC 9 VALUE 3.
       REPORT SECTION.
       RD  R CONTROL IS FINAL PAGE LIMIT IS 4 LINES.
       01  D TYPE IS DETAIL LINE NUMBER IS 2.
           02  COLUMN NUMBER IS 1 PIC 9 SOURCE IS A.
       01  E TYPE IS DETAIL LINE NUMBER IS 2.
           02  COLUMN NUMBER IS 1 PIC X VALUE 'A'.
      * 6 if A is added for each DETAIL, 3 if only for those which
      * have it.
       01  TYPE IS CONTROL FOOTING FINAL LINE NUMBER IS 3.
           02  COLUMN NUMBER IS 1 PIC 9 SUM A.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           INITIATE R.
           GENERATE D.
           GENERATE E.
           TERMINATE R.
           CLOSE F.
           OPEN INPUT B.
           IF S = '00'
               PERFORM READ-PARAGRAPH 50 TIMES.
           IF N = 0
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
           ELSE IF P = 0
               DISPLAY 'RULE run.reports gnucobol'
           ELSE IF T = 0
               DISPLAY 'RULE run.reports ibm'
           ELSE
               DISPLAY 'RULE run.reports cobol-85'.
           STOP RUN.
       READ-PARAGRAPH.
           IF S = '00'
               READ B AT END MOVE '10' TO S.
           IF S = '00'
               ADD 1 TO N
               IF RB = X'0C' ADD 1 TO P
               ELSE IF RB = '6' ADD 1 TO T.
