      $SET DBCS"3" DBSPACE"MIXED"
      * DBSPACE"MIXED" of Micro Focus (HRCDRHCDIR2J), as it runs:
      * in IF, EVALUATE and PERFORM UNTIL an alphanumeric item is equal
      * to SPACE with spaces of one byte and DBCS spaces (x"8140" in
      * Shift JIS) mixed, and of two data items of different lengths the
      * rest of the longer is compared with SPACE so; PIC N by pairs of
      * bytes. Comparisons which the page does not name go on where
      * the relation gives the same for equal operands (X >= SPACE),
      * and stop where it does not (X > SPACE).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MIXED1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(6).
       01 Y PIC X(4) VALUE "AB".
       01 I PIC 9 VALUE 0.
       01 N PIC N(2).
       01 S2 PIC X(2) VALUE SPACES.
       PROCEDURE DIVISION.
           MOVE X"208140208140" TO X
           IF X = SPACE DISPLAY "1" END-IF
           IF X NOT = SPACES DISPLAY "NO" END-IF
           EVALUATE X WHEN SPACE DISPLAY "2" END-EVALUATE
           EVALUATE TRUE WHEN X = SPACE DISPLAY "3" END-EVALUATE
           PERFORM UNTIL X = SPACE OR I = 5 ADD 1 TO I END-PERFORM
           DISPLAY I
           MOVE X"414220208140" TO X
           IF X = Y DISPLAY "5" END-IF
           IF Y NOT = X DISPLAY "NO" END-IF
           MOVE "AB" TO X
           IF X = "AB" DISPLAY "AB" END-IF
           IF X > SPACE DISPLAY "GT" END-IF
           MOVE X"208140204120" TO X
           IF X = SPACE DISPLAY "NO" ELSE DISPLAY "7" END-IF
           MOVE S2 TO N
           IF N = SPACE DISPLAY "6" END-IF
           MOVE X"208140208140" TO X
           IF X >= SPACE DISPLAY "GE" END-IF
           IF X > SPACE DISPLAY "GT" END-IF
           DISPLAY "NOT HERE"
           STOP RUN.
