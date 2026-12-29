      * MIDN names G as a subscript only, and DEEP changes it by its
      * GLOBAL name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC 9 GLOBAL.
       PROCEDURE DIVISION.
           MOVE 1 TO G.
           CALL "MIDN".
           DISPLAY G.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MIDN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC S9(9) COMP-5 OCCURS 3.
       PROCEDURE DIVISION.
           CALL "DEEP" GIVING E(G).
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEEP.
       PROCEDURE DIVISION.
           ADD 1 TO G.
           GOBACK GIVING 7.
       END PROGRAM DEEP.
       END PROGRAM MIDN.
       END PROGRAM OUTN.
