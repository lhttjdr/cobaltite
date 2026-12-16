       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE61.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEN2' FILE STATUS IS S.
           SELECT G ASSIGN TO 'PROBEN3' FILE STATUS IS T.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R PIC X(4).
       FD  G.
       01  Q PIC X(4).
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  T PIC XX VALUE SPACES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           DISPLAY 'RULE run.files.missing-for-update started'.
           OPEN I-O F.
           OPEN EXTEND G.
           IF S = '05' AND T = '05'
               DISPLAY 'RULE run.files.missing-for-update created'
           ELSE IF S = '35' AND T = '35'
               DISPLAY 'RULE run.files.missing-for-update error'
           ELSE
               DISPLAY 'RULE run.files.missing-for-update other'.
           STOP RUN.
