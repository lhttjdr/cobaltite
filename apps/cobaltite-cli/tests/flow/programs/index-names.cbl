      * Index-names in SET, SEARCH, PERFORM and as subscripts.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INDEXED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T VALUE "ABC".
          05 E PIC X OCCURS 3 INDEXED BY IX.
       PROCEDURE DIVISION.
           SET IX TO 2.
           DISPLAY E(IX).
           SEARCH E WHEN E(IX) = "C" DISPLAY "C".
           PERFORM VARYING IX FROM 1 BY 1 UNTIL IX > 2
               CONTINUE
           END-PERFORM.
           STOP RUN.
