       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC S9(5) VALUE -10000.
       01 G. 02 B PIC S9(4). 02 P PIC S9(3) COMP-3.
       01 T PIC S9(4).
       01 U PIC S9(3)V9 VALUE -0.4.
       PROCEDURE DIVISION.
       M.
           MOVE S TO B. IF B(4:1) = "p" DISPLAY "MOVE KEPT".
           MOVE S TO T. IF T = 0 DISPLAY "ZERO".
           COMPUTE B = 0 - 0.1. IF B(4:1) = "p" DISPLAY "COMP KEPT".
           MOVE S TO P. IF G(5:2) = X"000D" DISPLAY "PACK KEPT".
           STOP RUN.
