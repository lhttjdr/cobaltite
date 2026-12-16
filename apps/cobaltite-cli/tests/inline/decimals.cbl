      * Numbers with decimals, which compiled programs do in their code:
      * zoned, packed and binary items, sums of different scales,
      * products, what is cut off where an item has fewer decimals,
      * and comparisons. They are shown through zoned items.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DECIMALS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A3      PIC S9(3)V99        VALUE -123.45.
       01 B3      PIC 9(3)V99         VALUE 998.99.
       01 E1      PIC S9(3)V9         VALUE 1.5.
       01 F0      PIC S9(5)           VALUE 0.
       01 P5      PIC S9(5)V99 COMP-3 VALUE -12345.67.
       01 C4      PIC S9(4)V99 COMP   VALUE 12.34.
       01 D2      PIC 99V99 COMP-5    VALUE 0.50.
       01 G2      PIC 9(2)V99 COMP-3  VALUE 0.
       01 H       PIC S9(4) COMP      VALUE 1.
       01 ZA      PIC S9(7)V99.
       01 ZB      PIC 9(5)V99.
       01 ZC      PIC S9(7)V99.
       01 T.
          05 E    PIC S9(3)V99 COMP-3 OCCURS 5.
       PROCEDURE DIVISION.
           ADD 1 TO A3 B3 P5
           ADD 0.5 TO E1
           ADD D2 TO C4
           MOVE P5 TO ZA
           MOVE C4 TO ZC
           MOVE D2 TO ZB
           DISPLAY A3 " " B3 " " E1 " " ZA " " ZC " " ZB
           ADD 1000.125 TO B3
           SUBTRACT 1000.125 FROM A3
           COMPUTE E1 = E1 + 2.25
           MOVE P5 TO ZA
           DISPLAY A3 " " B3 " " E1 " " ZA
           COMPUTE A3 = A3 * 2.5
           COMPUTE C4 = C4 * C4
           COMPUTE E1 = E1 * E1 * E1
           MOVE P5 TO ZA
           MOVE C4 TO ZC
           DISPLAY A3 " " ZA " " ZC " " E1
           MULTIPLY E1 BY B3 GIVING F0
           MULTIPLY 0.001 BY C4 GIVING G2
           MOVE C4 TO ZC
           MOVE G2 TO ZB
           DISPLAY F0 " " ZB " " ZC
           COMPUTE E (H) = H * 1.5
           COMPUTE E (H + 1) = E (H) - 0.125
           MOVE E (2) TO ZA
           DISPLAY ZA
           IF A3 < B3 AND C4 > D2 AND E1 NOT = 1.5 AND G2 = 0
               DISPLAY "ORDERED"
           END-IF
           IF E1 * 2 < A3 - 700 OR C4 >= D2 * 100
               DISPLAY "COMPUTED"
           ELSE
               DISPLAY "NOT COMPUTED"
           END-IF
           STOP RUN.
