      * GIVING of GOBACK and EXIT PROGRAM of Micro Focus puts something into
      * the system area, and not into RETURN-CODE of the program, which INNER
      * shares with GIVER. The run gives the system area of GIVER back.
      * EXIT PROGRAM in GIVER, which runs first, goes on with the next
      * statement and evaluates nothing (HRLHLHPDF907, format 4).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC S9(9) COMP-5 VALUE 0.
       01 E PIC -9(4).
       01 I PIC 9 VALUE 9.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING T(I).
           EXIT PROGRAM GIVING T OF G(I).
           MOVE 3 TO RETURN-CODE.
           CALL "INNER" RETURNING R.
           MOVE R TO E.
           DISPLAY "R " E.
           MOVE RETURN-CODE TO E.
           DISPLAY "RC " E.
           CALL "OUTER".
           MOVE RETURN-CODE TO E.
           DISPLAY "RC " E.
           CALL "QUALIFIED".
           MOVE RETURN-CODE TO E.
           DISPLAY "RC " E.
           CALL "SUBSCRIPTED".
           MOVE RETURN-CODE TO E.
           DISPLAY "RC " E.
           GOBACK GIVING 7.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           GOBACK GIVING 42.
       END PROGRAM INNER.
       END PROGRAM GIVER.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       PROCEDURE DIVISION.
           MOVE 5 TO RETURN-CODE.
           EXIT PROGRAM GIVING 9.
       END PROGRAM OUTER.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. QUALIFIED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       01 G.
          05 A PIC S9(9) COMP-5 VALUE 1.
       01 H.
          05 A PIC S9(9) COMP-5 VALUE 21.
          05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 22.
       PROCEDURE DIVISION.
           MOVE 23 TO T(2).
           EXIT PROGRAM GIVING A OF H.
       END PROGRAM QUALIFIED.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBSCRIPTED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       01 G.
          05 A PIC S9(9) COMP-5 VALUE 1.
       01 H.
          05 A PIC S9(9) COMP-5 VALUE 21.
          05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 22.
       PROCEDURE DIVISION.
           MOVE 23 TO T(2).
           EXIT PROGRAM GIVING T OF H(I).
       END PROGRAM SUBSCRIPTED.
