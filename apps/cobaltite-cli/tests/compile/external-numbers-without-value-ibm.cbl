      * Numbers of EXTERNAL records without a value: DISPLAY shows their
      * characters, and what uses the number of one ends the run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X EXTERNAL PIC 99.
       01 G EXTERNAL.
          05 E1 PIC S9(3).
          05 E2 PIC S99 SIGN TRAILING SEPARATE.
          05 E3 PIC 9(3) COMP-3.
          05 E4 PIC 9(4) COMP.
       PROCEDURE DIVISION.
           IF X = LOW-VALUES DISPLAY "X LOW" END-IF
           IF G = LOW-VALUES DISPLAY "G LOW" END-IF
           INSPECT X REPLACING ALL X"00" BY "?"
           DISPLAY "<" X ">"
           DISPLAY "<" E4 ">"
           MOVE 12 TO X
           MOVE -3 TO E1
           CALL "S"
           DISPLAY "<" X ">"
           IF E1 = -3 DISPLAY "E1" END-IF
           ADD 1 TO E2
           DISPLAY "AFTER"
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X EXTERNAL PIC 99.
       PROCEDURE DIVISION.
           DISPLAY "<" X ">"
           ADD 1 TO X
           GOBACK.
       END PROGRAM S.
