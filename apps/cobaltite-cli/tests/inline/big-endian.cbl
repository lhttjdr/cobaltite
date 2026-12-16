      * COMP-5 with the highest byte first or the lowest, of each size,
      * shown through a numeric-edited item.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ENDIAN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N1      PIC 99     COMP-5 VALUE 98.
       01 N2      PIC S9(4)  COMP-5 VALUE -9998.
       01 N4      PIC 9(9)   COMP-5 VALUE 999999998.
       01 N8      PIC S9(18) COMP-5 VALUE -5.
       01 I       PIC 9(4)   COMP-5.
       01 T.
          05 E    PIC S9(9)  COMP-5 OCCURS 5.
       01 SHOWN   PIC -9(19).
       PROCEDURE DIVISION.
           ADD 300 TO N1
           SUBTRACT 40000 FROM N2
           ADD 5 TO N4
           COMPUTE N8 = N8 * N4 * N4 + N2
           MOVE N1 TO SHOWN
           DISPLAY SHOWN
           MOVE N2 TO SHOWN
           DISPLAY SHOWN
           MOVE N4 TO SHOWN
           DISPLAY SHOWN
           MOVE N8 TO SHOWN
           DISPLAY SHOWN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5
               COMPUTE E (I) = N2 * I - N1
           END-PERFORM
           MOVE E (5) TO SHOWN
           DISPLAY SHOWN
           IF N8 < N2 AND E (2) NOT = E (3)
               DISPLAY "ORDERED"
           END-IF
           STOP RUN.
