       IDENTIFICATION DIVISION.
       PROGRAM-ID. STL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T. 05 E PIC X OCCURS 9 INDEXED BY IX.
       01 TT. 05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.
       01 TR REDEFINES TT.
          05 FILLER USAGE INDEX.
          05 Q USAGE INDEX.
          05 FILLER USAGE INDEX.
       PROCEDURE DIVISION.
           SET JX TO 2
           SET Q TO JX
           SET JX TO 1
           DISPLAY "before"
           SET JX TI(JX) TO Q
           SET IX TO JX
           DISPLAY "ran"
           GOBACK.
