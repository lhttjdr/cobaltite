      * cobc 3.2 finds the item after RETURNING when the program has
      * come back (measured 2026-12-29).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CSUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3.
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           MOVE 1 TO T(1) MOVE 2 TO T(2) MOVE 3 TO T(3).
           CALL "SUBC" USING I RETURNING T(I).
           DISPLAY T(1) " " T(2) " " T(3) " " I.
           STOP RUN.
       END PROGRAM CSUB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC 9.
       PROCEDURE DIVISION USING A.
           MOVE 3 TO A.
           MOVE 7 TO RETURN-CODE.
           GOBACK.
       END PROGRAM SUBC.
