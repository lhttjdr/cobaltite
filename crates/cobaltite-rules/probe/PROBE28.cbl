       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE28.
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
           SORT S ON ASCENDING KEY K
               INPUT PROCEDURE IS GIVE-SECTION
               OUTPUT PROCEDURE IS TAKE-SECTION.
           STOP RUN.
       GIVE-SECTION SECTION.
       GIVE-PARAGRAPH.
           MOVE 'ABCDE' TO R.
           RELEASE K.
       TAKE-SECTION SECTION.
       TAKE-PARAGRAPH.
           MOVE '.....' TO R.
           RETURN S AT END MOVE 9 TO N.
           IF R = 'ABCDE'
               DISPLAY 'RULE run.sort.records whole-area'
           ELSE IF R = 'AB...' OR 'AB   '
               DISPLAY 'RULE run.sort.records as-released'
           ELSE
               DISPLAY 'RULE run.sort.records other'.
