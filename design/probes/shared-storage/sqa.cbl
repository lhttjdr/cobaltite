       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T. 05 E PIC X OCCURS 9 INDEXED BY IX.
       01 TT. 05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.
       01 TR REDEFINES TT.
          05 FILLER USAGE INDEX.
          05 Q USAGE INDEX.
          05 FILLER USAGE INDEX.
       01 N PIC 9.
       PROCEDURE DIVISION.
           SET JX TO 2
           SET TI(1) TO JX
           SET JX TO 3
           SET Q TO JX
           SET JX TO 1
           DISPLAY "before"
           SET JX Q TO TI(JX)
           SET IX TO Q
           SET N TO IX
           DISPLAY N
           GOBACK.
