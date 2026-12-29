      * What a program which is only described sets can be a subscript of
      * the item after GIVING, which is found before (ANSI X3.23-1985,
      * 4.3.8, IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DSUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3.
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           MOVE 1 TO T(1) MOVE 2 TO T(2) MOVE 3 TO T(3).
           CALL "OUTSIDE" USING I GIVING T(I).
           DISPLAY T(1) T(2) T(3) " " I.
           STOP RUN.
