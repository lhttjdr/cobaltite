      * The subscript after GIVING is changed by S, which gets it from
      * SUBG by its EXTERNAL name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC S9(9) COMP-5 OCCURS 3.
       01 I PIC 9 EXTERNAL.
       PROCEDURE DIVISION.
           MOVE 1 TO I.
           CALL "SUBG" GIVING E(I).
           DISPLAY I.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       PROCEDURE DIVISION.
           CALL "S" USING I.
           GOBACK GIVING 7.
       END PROGRAM SUBG.
       END PROGRAM OUTS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION USING L.
           ADD 1 TO L.
           GOBACK.
       END PROGRAM S.
