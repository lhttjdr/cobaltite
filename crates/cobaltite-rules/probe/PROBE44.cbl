       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE44.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEF1' FILE STATUS IS S.
           SELECT W ASSIGN TO SORTWK01.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R PIC X(4).
       SD  W.
       01  RW PIC X(4).
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-SECTION SECTION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           MOVE 'ABCD' TO R.
           WRITE R.
           CLOSE F.
           MOVE '--' TO S.
           SORT W ON ASCENDING KEY RW
               USING F
               OUTPUT PROCEDURE IS TAKE-SECTION.
           IF N NOT = 1
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
           ELSE IF S = '--'
               DISPLAY 'RULE run.sort.file-status kept'
           ELSE
               DISPLAY 'RULE run.sort.file-status set'.
           STOP RUN.
       TAKE-SECTION SECTION.
       TAKE-PARAGRAPH.
           RETURN W AT END MOVE 2 TO N.
           IF RW = 'ABCD'
               ADD 1 TO N.
