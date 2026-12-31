       IDENTIFICATION DIVISION.
       PROGRAM-ID. SVO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R.
          05 V PIC X.
          05 Q2 USAGE POINTER.
       01 R0.
          05 V0 PIC X.
          05 X0 USAGE POINTER.
       LINKAGE SECTION.
       01 NODE.
          05 W PIC X.
          05 NEXT-P USAGE POINTER.
       PROCEDURE DIVISION.
           SET Q2 TO ADDRESS OF R0
           SET X0 TO NULL
           SET ADDRESS OF NODE TO ADDRESS OF R
           DISPLAY "before"
           SET ADDRESS OF NODE NEXT-P OF NODE TO Q2
           IF X0 = NULL DISPLAY "null" ELSE DISPLAY "set" END-IF
           GOBACK.
