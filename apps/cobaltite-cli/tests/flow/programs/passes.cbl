      * What a CALL passes: a group of which a part is used, an element
      * in a loop, a copy, a value, and the item after GIVING.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 G1 PIC 9 VALUE 1.
          05 G2 PIC 9 VALUE 2.
       01 T.
          05 E PIC 9 VALUE 0 OCCURS 3.
       01 Y PIC 9 VALUE 3.
       01 Z PIC S9(9) COMP-5 VALUE 4.
       01 R PIC S9(9) COMP-5.
       01 I PIC 9.
       PROCEDURE DIVISION.
           CALL "S" USING G BY CONTENT Y BY VALUE Z GIVING R.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2
               CALL "ONE" USING E(I)
                   ON EXCEPTION DISPLAY "NONE"
               END-CALL
           END-PERFORM.
           DISPLAY G T R.
           STOP RUN.
       END PROGRAM OUTC.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LG.
          05 L1 PIC 9.
          05 L2 PIC 9.
       01 LY PIC 9.
       01 LZ PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING LG LY BY VALUE LZ.
           ADD LY TO L2.
           GOBACK GIVING LZ.
       END PROGRAM S.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ONE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LE PIC 9.
       PROCEDURE DIVISION USING LE.
           ADD 1 TO LE.
           GOBACK.
       END PROGRAM ONE.
