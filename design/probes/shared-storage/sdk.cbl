       IDENTIFICATION DIVISION.
       PROGRAM-ID. SDK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC X(8) VALUE "ABCDEFGH".
       01 Q1 USAGE POINTER.
       01 KR REDEFINES Q1.
          05 K PIC S9(4) COMP-5.
       01 QT.
          05 QE USAGE POINTER OCCURS 2.
       01 Q2 USAGE POINTER.
       PROCEDURE DIVISION.
           SET QE(1) QE(2) TO ADDRESS OF G
           SET Q2 TO NULL
           MOVE 1 TO K
           SET Q1 QE(K + 1) TO Q2
           IF QE(1) = NULL DISPLAY "first" END-IF
           IF QE(2) = NULL DISPLAY "second" END-IF
           GOBACK.
