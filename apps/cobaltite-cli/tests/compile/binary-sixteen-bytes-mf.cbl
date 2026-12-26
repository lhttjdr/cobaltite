      * BINARY (16) and COMP-5 (16) without a sign (HRLHLHPDF40Q,
      * HRLHLHCLANU943): 2 ** 127 or more is stored, but refused where
      * it is read, compiled as by run; it is no negative number.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(4) BINARY(16).
       01 NX REDEFINES N PIC X(16).
       01 C PIC 9(9) COMP-5(16) VALUE 0.
       01 CX REDEFINES C PIC X(16).
       01 W PIC 9(38) VALUE 99999999999999999999999999999999999999.
       01 E PIC -9(4).
       PROCEDURE DIVISION.
           MOVE HIGH-VALUES TO NX
           MOVE X"7F" TO NX(1:1)
           IF N > W DISPLAY "LARGE" END-IF
           MOVE -1 TO C
           IF CX = HIGH-VALUES DISPLAY "STORED" END-IF
           COMPUTE C = W + W
           IF CX(1:1) = X"96" OR CX(16:1) = X"96" DISPLAY "SUM" END-IF
           MOVE 7 TO C
           ADD 1 TO C
           MOVE C TO E
           DISPLAY E
           MOVE HIGH-VALUES TO NX
           DISPLAY "BEFORE"
           IF N > 0 DISPLAY "AFTER" ELSE DISPLAY "AFTER" END-IF
           STOP RUN.
