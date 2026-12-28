      * INITIALIZE leaves FILLER as it is.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LEFT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC X.
          05 FILLER PIC X.
       PROCEDURE DIVISION.
           MOVE "AB" TO G.
           INITIALIZE G.
           DISPLAY G.
           STOP RUN.
