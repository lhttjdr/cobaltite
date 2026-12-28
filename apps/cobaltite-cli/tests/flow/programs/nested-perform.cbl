      * What follows a PERFORM of a paragraph which ends with a PERFORM.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NESTED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC 9 VALUE 0.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-1.
           PERFORM SET-X.
           DISPLAY X.
       AGAIN.
           MOVE 0 TO N.
           PERFORM COUNTED 2 TIMES.
           STOP RUN.
       COUNTED.
           ADD 1 TO N.
           PERFORM LAST-1.
       BACK.
           GO TO AGAIN.
       SET-X.
           MOVE 1 TO X.
           PERFORM LAST-1.
       LAST-1.
           CONTINUE.
