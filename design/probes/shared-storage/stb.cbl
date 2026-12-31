      $SET NOP64
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC X(8) VALUE "ABCDEFGH".
       01 QT.
          05 QE USAGE POINTER OCCURS 3 INDEXED BY JX.
       01 QR REDEFINES QT.
          05 FILLER PIC X(4).
          05 N PIC S9(9) COMP-5.
          05 FILLER PIC X(4).
       PROCEDURE DIVISION.
           SET QE(1) TO ADDRESS OF G
           SET QE(2) TO ADDRESS OF G
           SET JX TO 1
           MOVE 1 TO N
           DISPLAY "before"
           SET JX QE(JX) UP BY N
           DISPLAY "ran"
           GOBACK.
