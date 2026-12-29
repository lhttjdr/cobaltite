      * Two index-names of one table in one statement.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INDEX2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T VALUE "ABC".
          05 E PIC X OCCURS 3 INDEXED BY IX IY.
       PROCEDURE DIVISION.
           SET IX TO 3.
           SET IX TO 1.
           SET IY TO 2.
           MOVE E(IX) TO E(IY).
           DISPLAY T.
           STOP RUN.
