      * Statements which name the item that a table depends on, and one
      * which needs it only for the length of the table.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 3.
       01 T.
          05 E PIC X OCCURS 0 TO 3 DEPENDING ON N.
       01 W PIC 9.
       PROCEDURE DIVISION.
           MOVE N TO W.
           DISPLAY N.
           MOVE "AB" TO T.
           STOP RUN.
