       IDENTIFICATION DIVISION.
       PROGRAM-ID. STU.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T. 05 E PIC X OCCURS 9 INDEXED BY IX.
       01 G.
          05 IA USAGE INDEX.
          05 FILLER PIC X(8).
       01 H REDEFINES G.
          05 FILLER PIC X(2).
          05 IB USAGE INDEX.
          05 FILLER PIC X(6).
       01 IC USAGE INDEX.
       PROCEDURE DIVISION.
           SET IX TO 3
           SET IA TO IX
           SET IB IC TO IA
           SET IX TO IC
           IF IX = 3 DISPLAY "same" ELSE DISPLAY "no" END-IF
           GOBACK.
