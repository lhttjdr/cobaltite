      $SET COMP"UNPACKED"
      * COMP"UNPACKED" (zms1742952256573, ldo1742952238637; RM/COBOL
      * User's Guide 12, pp. 461-462): a digit a byte and a sign byte,
      * 0Dh or 0Ch. A byte which is neither is refused where it is read
      * (UDI016), compiled as by run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 S PIC S9(3)V99 COMP VALUE -731.24.
          05 U PIC 9(3) COMP VALUE 12.
       01 D PIC -9(3).99.
       PROCEDURE DIVISION.
           IF G(1:6) = X"07030102040D" DISPLAY "S RM" END-IF
           ADD 1.5 TO S
           ADD 7 TO U
           MOVE S TO D
           DISPLAY D " " U
           IF G = X"07020907040D000109" DISPLAY "G RM" END-IF
           MOVE X"0E" TO G(6:1)
           DISPLAY "BEFORE"
           ADD 1 TO S
           DISPLAY "AFTER"
           STOP RUN.
