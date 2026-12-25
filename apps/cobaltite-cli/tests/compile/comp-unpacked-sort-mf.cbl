      $SET COMP"UNPACKED"
      * UDI016 where a key of SORT is read (zms1742952256573,
      * ldo1742952238637; RM/COBOL User's Guide 12, pp. 461-462):
      * compiled as by run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E OCCURS 2 ASCENDING KEY K.
             10 K PIC 9(3) COMP.
       PROCEDURE DIVISION.
           MOVE X"000002000001" TO T
           SORT E
           IF T = X"000001000002" DISPLAY "SORTED" END-IF
           MOVE X"1F" TO T(3:1)
           DISPLAY "BEFORE"
           SORT E
           DISPLAY "AFTER"
           STOP RUN.
