      * S changes G as its parameter, INNR uses it by its GLOBAL name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC 9 GLOBAL.
       PROCEDURE DIVISION.
           MOVE 1 TO G.
           CALL "S" USING G.
           CALL "INNR".
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNR.
       PROCEDURE DIVISION.
           DISPLAY G.
           GOBACK.
       END PROGRAM INNR.
       END PROGRAM OUTR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION USING L.
           ADD 1 TO L.
           GOBACK.
       END PROGRAM S.
