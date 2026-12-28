      * A table with DEPENDING ON: its count, a move to it, and SEARCH.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COUNTED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 3.
       01 T.
          05 E PIC X OCCURS 0 TO 3 DEPENDING ON N
             INDEXED BY X.
       01 W PIC X(3).
       PROCEDURE DIVISION.
           MOVE "ABC" TO T.
           MOVE 1 TO N.
           MOVE "Z" TO T.
           MOVE 3 TO N.
           DISPLAY T.
           MOVE T TO W.
           SET X TO 1.
           SEARCH E WHEN E (X) = "B" DISPLAY "FOUND".
           STOP RUN.
