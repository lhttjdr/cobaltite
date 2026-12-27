      $SET HOST-NUMMOVE"2" HOST-NUMCOMPARE"2"
      * HOST-NUMMOVE"2" and HOST-NUMCOMPARE"2" are the form without a
      * value (cyadir of Server Express 1.0 to 2.2 SP1; HRCDRHCDIR8U,
      * HRCDRHCDIR8T): a number which is not valid stops the program.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(3) VALUE "123".
       01 N REDEFINES X PIC 9(3).
       01 T PIC X(3).
       01 Y PIC X VALUE "N".
       PROCEDURE DIVISION.
           MOVE N TO T
           IF N > 5 MOVE "Y" TO Y END-IF
           DISPLAY T " " Y
           MOVE "A1B" TO X
           MOVE N TO T
           DISPLAY "NOT HERE"
           STOP RUN.
