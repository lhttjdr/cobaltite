      * Each program has an index-name IX of its own.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T GLOBAL VALUE "ABC".
          05 E PIC X OCCURS 3 INDEXED BY IX.
       PROCEDURE DIVISION.
           SET IX TO 1.
           CALL "INNX".
           DISPLAY E(IX).
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 U VALUE "DEF".
          05 F PIC X OCCURS 3 INDEXED BY IX.
       PROCEDURE DIVISION.
           SET IX TO 2.
           DISPLAY F(IX).
           GOBACK.
       END PROGRAM INNX.
       END PROGRAM OUTX.
