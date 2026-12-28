      * Items which a called program uses by their GLOBAL name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GLOBALS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC 9 GLOBAL.
       PROCEDURE DIVISION.
           MOVE 1 TO G.
           CALL "INNER".
           DISPLAY G.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           ADD 1 TO G.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM GLOBALS.
