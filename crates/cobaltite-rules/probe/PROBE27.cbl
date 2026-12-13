       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE27.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT S ASSIGN TO SORTWK01.
       DATA DIVISION.
       FILE SECTION.
       SD  S.
       01  R PIC X(5).
       01  K PIC X(2).
       WORKING-STORAGE SECTION.
       01  N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           DISPLAY 'RULE run.sort.return-after-end started'.
           SORT S ON ASCENDING KEY K
               INPUT PROCEDURE IS GIVE-SECTION
               OUTPUT PROCEDURE IS TAKE-SECTION.
           IF N = 2
               DISPLAY 'RULE run.sort.return-after-end at-end'
           ELSE
               DISPLAY 'RULE run.sort.return-after-end error'.
           MOVE 0 TO SORT-RETURN.
           STOP RUN.
       GIVE-SECTION SECTION.
       GIVE-PARAGRAPH.
           MOVE 'ABCDE' TO R.
           RELEASE R.
       TAKE-SECTION SECTION.
       TAKE-PARAGRAPH.
           RETURN S AT END MOVE 9 TO N.
           RETURN S AT END ADD 1 TO N.
           RETURN S AT END ADD 1 TO N.
