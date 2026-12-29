      * What is passed is a part of a parameter, at the same place in it
      * as G is in the storage of the program.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTR2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC X(9) VALUE "ABCDEFG12".
       PROCEDURE DIVISION.
           CALL "MIDR" USING Z.
           STOP RUN.
       END PROGRAM OUTR2.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MIDR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC 9 GLOBAL.
       LINKAGE SECTION.
       01 P.
          05 P1 PIC X(4).
          05 P2 PIC X.
          05 FILLER PIC X(4).
       PROCEDURE DIVISION USING P.
           MOVE 1 TO G.
           CALL "INR" USING P2.
           DISPLAY G.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INR.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X.
       PROCEDURE DIVISION USING L.
           ADD 1 TO G.
           DISPLAY L.
           GOBACK.
       END PROGRAM INR.
       END PROGRAM MIDR.
