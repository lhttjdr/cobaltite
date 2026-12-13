       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE43.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBENO'.
           SELECT W ASSIGN TO SORTWK01.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R PIC X(4).
       SD  W.
       01  RW PIC X(4).
       WORKING-STORAGE SECTION.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-SECTION SECTION.
       MAIN-PARAGRAPH.
           DISPLAY 'RULE run.sort.missing-files started'.
           SORT W ON ASCENDING KEY RW
               USING F
               OUTPUT PROCEDURE IS TAKE-SECTION.
           IF N = 1 AND SORT-RETURN = 16
               DISPLAY 'RULE run.sort.missing-files left-out'
           ELSE
               DISPLAY 'RULE run.sort.missing-files other'.
           MOVE 0 TO SORT-RETURN.
           STOP RUN.
       TAKE-SECTION SECTION.
       TAKE-PARAGRAPH.
           RETURN W AT END MOVE 1 TO N.
