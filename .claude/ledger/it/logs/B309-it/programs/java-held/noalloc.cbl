       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 PT POINTER.
       01 RC PIC 9(9) COMP-5.
       01 N PIC 9.
       01 WW PIC X(40) VALUE LOW-VALUES.
       01 T.
          05 E PIC X OCCURS 9 INDEXED BY IX.
       LINKAGE SECTION.
       01 TT.
          05 TI USAGE INDEX OCCURS 3 INDEXED BY JX.
       PROCEDURE DIVISION.
           SET PT TO ADDRESS OF WW
           SET ADDRESS OF TT TO PT
           SET JX TO 2
           SET TI(1) TO JX
           SET JX TO 1
           SET JX IX TO TI(JX)
           SET N TO IX
           DISPLAY N
           SET JX IX TO TI(JX)
           DISPLAY "after"
           GOBACK.
       END PROGRAM M.
