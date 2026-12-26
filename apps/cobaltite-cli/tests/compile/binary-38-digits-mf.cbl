      * COMP, COMP-5 and COMP-X of 19 to 38 digits, and X(9)
      * (HRLHLHCLANU935, HRLHLHCLANU943), compiled as by run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(38) COMP-X VALUE 0.
       01 AX REDEFINES A PIC X(16).
       01 B PIC 9(20) COMP-5 VALUE 0.
       01 BX REDEFINES B PIC X(9).
       01 C PIC S9(21) COMP VALUE 0.
       01 D PIC X(9) COMP-X VALUE 0.
       01 W PIC 9(38) VALUE 12345678901234567890123456789012345678.
       01 N PIC 9(38).
       PROCEDURE DIVISION.
           MOVE W TO A
           ADD 1 TO A
           MOVE A TO N
           DISPLAY N
           MOVE 99999999999999999999 TO B
           ADD 1 TO B ON SIZE ERROR DISPLAY "SIZE" END-ADD
           ADD 1 TO B
           MOVE B TO N
           DISPLAY N
           MOVE 1234567890123456789012 TO C
           MOVE C TO N
           DISPLAY N
           SUBTRACT 1 FROM C GIVING D
           DISPLAY B
           MOVE 258 TO A B
           IF AX(15:2) = X"0102" AND BX(1:2) = X"0201"
               DISPLAY "ORDER"
           END-IF
           IF D < C DISPLAY "LESS" END-IF
           MOVE HIGH-VALUES TO AX
           DISPLAY "BEFORE"
           IF A > 0 DISPLAY "AFTER" ELSE DISPLAY "AFTER" END-IF
           STOP RUN.
