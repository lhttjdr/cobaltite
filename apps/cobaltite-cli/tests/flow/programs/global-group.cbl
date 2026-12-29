      * MIDG passes the group, LOWG changes a part of it by its name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 GG GLOBAL.
          05 G1 PIC 9.
          05 G2 PIC 9.
       PROCEDURE DIVISION.
           MOVE 11 TO GG.
           CALL "MIDG".
           DISPLAY GG.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MIDG.
       PROCEDURE DIVISION.
           CALL "LOWG" USING GG.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOWG.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC XX.
       PROCEDURE DIVISION USING L.
           ADD 1 TO G1.
           GOBACK.
       END PROGRAM LOWG.
       END PROGRAM MIDG.
       END PROGRAM OUTB.
