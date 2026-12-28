      * What one call of a program leaves for the next.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLED.
       PROCEDURE DIVISION.
           CALL "INNER".
           CALL "INNER".
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO N.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM CALLED.
