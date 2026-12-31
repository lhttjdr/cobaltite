       IDENTIFICATION DIVISION.
       PROGRAM-ID. STA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Q1 USAGE POINTER.
       01 KR REDEFINES Q1.
          05 K PIC S9(4) COMP-5.
       01 QT.
          05 QE USAGE POINTER OCCURS 2.
       01 QR REDEFINES QT.
          05 FILLER USAGE POINTER.
          05 Q2 USAGE POINTER.
       PROCEDURE DIVISION.
           SET Q2 TO NULL
           MOVE 1 TO K
           DISPLAY "before"
           SET Q1 QE(K + 1) TO Q2
           DISPLAY "ran"
           GOBACK.
