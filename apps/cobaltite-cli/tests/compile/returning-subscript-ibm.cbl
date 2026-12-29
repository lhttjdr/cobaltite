      * The value goes into the item as by a MOVE, whose subscripting is
      * "evaluated immediately before the data is moved into that
      * receiving field": when the program has come back (Enterprise
      * COBOL 6.4 Language Reference, pages 323 and 401).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RSUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC 9(9) BINARY OCCURS 3.
          05 C PIC X(3) OCCURS 3.
       01 I PIC 9.
       PROCEDURE DIVISION.
           MOVE 1 TO T(1) MOVE 2 TO T(2) MOVE 3 TO T(3).
           MOVE 2 TO I.
           CALL "SUBR" USING I RETURNING T(I).
           DISPLAY T(1) T(2) T(3) " " I.
           MOVE ALL "-" TO C(1) C(2) C(3).
           MOVE 2 TO I.
           CALL "SUBC" USING I RETURNING C(I).
           DISPLAY C(1) C(2) C(3) " " I.
           GOBACK.
       END PROGRAM RSUB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBR.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC 9.
       01 V PIC 9(9) BINARY.
       PROCEDURE DIVISION
           USING A RETURNING V.
           MOVE 3 TO A.
           MOVE 7 TO V.
           GOBACK.
       END PROGRAM SUBR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC 9.
       01 V PIC X(3).
       PROCEDURE DIVISION
           USING A RETURNING V.
           MOVE 3 TO A.
           MOVE "abc" TO V.
           GOBACK.
       END PROGRAM SUBC.
