      * The item after GIVING of a CALL is the one which its subscript
      * names before the CALL: subscripts are evaluated as the first
      * operation of the statement (ANSI X3.23-1985, 4.3.8, IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GSUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 4.
       01 D.
          05 R OCCURS 2.
             10 E PIC S9(9) COMP-5 OCCURS 2.
       01 I PIC 9.
       01 J PIC 9.
       01 W PIC X(4) VALUE "SUBA".
       PROCEDURE DIVISION.
           PERFORM FILL-T.
           CALL "SUBA" USING I GIVING T(I).
           PERFORM SHOW-T.
           PERFORM FILL-T.
           CALL "SUBA" USING I RETURNING T(I).
           PERFORM SHOW-T.
           PERFORM FILL-T.
           CALL "SUBA" USING I GIVING INTO T(I).
           PERFORM SHOW-T.
           PERFORM FILL-T.
           CALL "SUBA" USING I GIVING T(I + 1).
           PERFORM SHOW-T.
           PERFORM FILL-T.
           CALL W USING I GIVING T(I).
           PERFORM SHOW-T.
      *    The program which is called has a CALL of the same kind.
           PERFORM FILL-T.
           CALL "SUBN" USING I GIVING T(I).
           PERFORM SHOW-T.
      *    Two subscripts, both changed.
           MOVE 0 TO E(1 1) E(1 2) E(2 1) E(2 2).
           MOVE 1 TO I MOVE 2 TO J.
           CALL "SUBT" USING I J GIVING E(I J).
           DISPLAY E(1 1) E(1 2) E(2 1) E(2 2).
      *    No such program: nothing is given back.
           PERFORM FILL-T.
           CALL "SUBZ" USING I GIVING T(I)
               ON EXCEPTION MOVE 3 TO I MOVE 9 TO T(I)
           END-CALL.
           PERFORM SHOW-T.
           CALL "SUBA" USING I GIVING T(I)
               NOT ON EXCEPTION MOVE 5 TO T(I)
           END-CALL.
           PERFORM SHOW-T.
           STOP RUN.
       FILL-T.
           MOVE 1 TO T(1) MOVE 2 TO T(2) MOVE 3 TO T(3)
           MOVE 4 TO T(4) MOVE 2 TO I.
       SHOW-T.
           DISPLAY T(1) T(2) T(3) T(4) " " I.
       END PROGRAM GSUB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBA.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC 9.
       PROCEDURE DIVISION USING A.
           MOVE 3 TO A.
           GOBACK GIVING 7.
       END PROGRAM SUBA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 U PIC S9(9) COMP-5 OCCURS 3 VALUE 0.
       01 K PIC 9 VALUE 1.
       LINKAGE SECTION.
       01 A PIC 9.
       PROCEDURE DIVISION USING A.
           CALL "SUBA" USING K GIVING U(K).
           ADD 5 TO U(1).
           MOVE 4 TO A.
           GOBACK GIVING U(1).
       END PROGRAM SUBN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBT.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC 9.
       01 B PIC 9.
       PROCEDURE DIVISION USING A B.
           MOVE 2 TO A MOVE 1 TO B.
           GOBACK GIVING 7.
       END PROGRAM SUBT.
