      * SG gets G as its parameter and changes it by its GLOBAL name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC 9 GLOBAL.
       PROCEDURE DIVISION.
           MOVE 1 TO G.
           CALL "SG" USING G.
           DISPLAY G.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SG.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION USING L.
           ADD 1 TO G.
           GOBACK.
       END PROGRAM SG.
       END PROGRAM OUTT.
