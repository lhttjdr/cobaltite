      * What a program which is only described sets can be a subscript of
      * the item after RETURNING, which cobc 3.2 evaluates when the
      * program has come back (measured: returning-subscript-gc.cbl).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DSUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC 9(9) BINARY OCCURS 3.
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           MOVE 1 TO T(1) MOVE 2 TO T(2) MOVE 3 TO T(3).
           CALL "OUTSIDE" USING I RETURNING T(I).
           DISPLAY T(1) T(2) T(3) " " I.
           STOP RUN.
