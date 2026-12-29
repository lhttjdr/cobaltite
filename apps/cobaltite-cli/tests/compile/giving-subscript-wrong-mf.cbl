      * The subscript of the item after GIVING counts before the CALL, also
      * where it is wrong then and the program would set a right one
      * (ANSI X3.23-1985, 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBWRONG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 1.
       01 I PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           DISPLAY "A".
           CALL "SETSI" USING I GIVING T(I).
           DISPLAY "B".
           STOP RUN.
       END PROGRAM SUBWRONG.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETSI.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9.
       PROCEDURE DIVISION USING N.
           DISPLAY "CALLED".
           MOVE 2 TO N.
           GOBACK GIVING 7.
       END PROGRAM SETSI.
