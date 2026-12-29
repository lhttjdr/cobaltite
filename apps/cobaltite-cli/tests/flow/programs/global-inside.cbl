      * Two programs in one use its item by the GLOBAL name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC 9 GLOBAL.
       PROCEDURE DIVISION.
           MOVE 1 TO G.
           CALL "ADDS".
           CALL "SHOWS".
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDS.
       PROCEDURE DIVISION.
           ADD 1 TO G.
           GOBACK.
       END PROGRAM ADDS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWS.
       PROCEDURE DIVISION.
           DISPLAY G.
           IF G = 2 DISPLAY "TWO".
           GOBACK.
       END PROGRAM SHOWS.
       END PROGRAM OUTG.
