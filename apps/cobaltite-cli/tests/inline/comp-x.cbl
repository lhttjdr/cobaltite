      * COMP-X of Micro Focus: of any number of bytes, big-endian, and
      * negative numbers as the complement of two.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMPX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X1      PIC X      COMP-X VALUE 250.
       01 X3      PIC 9(5)   COMP-X VALUE 99990.
       01 X5      PIC X(5)   COMP-X VALUE 3.
       01 Y2      PIC S9(4)  COMP-X VALUE -5.
       01 N3      PIC 9(6)   COMP-5 VALUE 9.
       01 SHOWN   PIC -9(18).
       PROCEDURE DIVISION.
           ADD 10 TO X1 X3
           MOVE X1 TO SHOWN
           DISPLAY SHOWN
           MOVE X3 TO SHOWN
           DISPLAY SHOWN
           SUBTRACT 300 FROM X1
           COMPUTE X5 = X5 * 1000000 * 1000000 - X3
           COMPUTE Y2 = Y2 * 9999 + X1
           SUBTRACT 10 FROM N3
           MOVE X1 TO SHOWN
           DISPLAY SHOWN
           MOVE X5 TO SHOWN
           DISPLAY SHOWN
           MOVE Y2 TO SHOWN
           DISPLAY SHOWN
           DISPLAY N3
           IF X5 > X3 AND Y2 < 0 AND N3 NOT = 1
               DISPLAY "ORDERED"
           END-IF
           STOP RUN.
