      $SET SIGN"REALIA"
      * SIGN"REALIA" of Micro Focus: the signs in the digits of zoned
      * items and in the last half byte of packed ones.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIGNS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC S9(3).
       01 X REDEFINES N PIC X(3).
       01 P PIC S9(3) COMP-3.
       01 Q REDEFINES P PIC X(2).
       01 U PIC 9(3) COMP-3.
       01 V REDEFINES U PIC X(2).
       01 E PIC -9(3).
       PROCEDURE DIVISION.
           MOVE -125 TO N.
           DISPLAY X.
           ADD 1 TO N.
           MOVE N TO E.
           DISPLAY E.
           IF N NUMERIC
               DISPLAY "NUMERIC"
           END-IF.
           MOVE 125 TO P.
           DISPLAY FUNCTION HEX-OF(Q).
           SUBTRACT 300 FROM P.
           DISPLAY FUNCTION HEX-OF(Q).
           MOVE 125 TO U.
           DISPLAY FUNCTION HEX-OF(V).
           IF P NUMERIC AND U NUMERIC
               DISPLAY "NUMERIC"
           END-IF.
           STOP RUN.
