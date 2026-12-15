      * GIVING of GOBACK and EXIT PROGRAM of Micro Focus puts something into
      * the system area, and not into RETURN-CODE of the program, which INNER
      * shares with GIVER. The run gives the system area of GIVER back.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC S9(9) COMP-5 VALUE 0.
       01 E PIC -9(4).
       PROCEDURE DIVISION.
           MOVE 3 TO RETURN-CODE.
           CALL "INNER" RETURNING R.
           MOVE R TO E.
           DISPLAY "R " E.
           MOVE RETURN-CODE TO E.
           DISPLAY "RC " E.
           CALL "OUTER".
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
