      $SET NOP64
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC X(8) VALUE "ABCDEFGH".
       01 Q1 USAGE POINTER.
       01 KR REDEFINES Q1.
          05 FILLER PIC X(3).
          05 K PIC X COMP-X.
       01 QT.
          05 QE USAGE POINTER OCCURS 2.
       01 QR REDEFINES QT.
          05 N PIC S9(9) COMP-5.
          05 FILLER PIC X(4).
       PROCEDURE DIVISION.
           SET Q1 TO ADDRESS OF G
           MOVE 1 TO N
           DISPLAY "before " K
           SET Q1 QE(K + 1) UP BY N
           DISPLAY "ran"
           GOBACK.
