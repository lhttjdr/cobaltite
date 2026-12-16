      * ROUNDED and ON SIZE ERROR, which compiled programs do in their
      * code: halves are rounded away from zero, and a value which does
      * not fit its item is left to the runtime, so that the item keeps
      * what it had and the statement tells of the size error.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ROUNDING.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A       PIC S9(3)V9         VALUE 0.
       01 B       PIC S9(3)           VALUE 0.
       01 C       PIC 9(3)            VALUE 0.
       01 D       PIC S9(4) COMP      VALUE 0.
       01 G       PIC S9(4) COMP-5    VALUE 0.
       01 P       PIC S9(3)V99 COMP-3 VALUE 0.
       01 F       PIC S9(5)           VALUE 0.
       01 Z       PIC S9(9)V99.
       PROCEDURE DIVISION.
      *    Halves away from zero: to one decimal, and to none.
           COMPUTE A ROUNDED = 1.25
           COMPUTE B ROUNDED = 1.5
           COMPUTE C ROUNDED = 2.5
           DISPLAY A " " B " " C
           COMPUTE A ROUNDED = -1.25
           COMPUTE B ROUNDED = -1.5
           COMPUTE F ROUNDED = -2.5
           DISPLAY A " " B " " F
      *    What is not a half, and what is only cut off.
           COMPUTE B ROUNDED = 1.4
           COMPUTE F ROUNDED = -1.4
           COMPUTE A = 1.99
           DISPLAY B " " F " " A
           COMPUTE P ROUNDED = 1.005
           MOVE P TO Z
           DISPLAY Z
      *    A value which does not fit, with and without ON SIZE ERROR.
           MOVE 123 TO B
           COMPUTE B = 1000
               ON SIZE ERROR DISPLAY "B TOO LARGE"
           END-COMPUTE
           DISPLAY B
           COMPUTE B = 1000
           DISPLAY B
      *    Rounding is what makes it too large.
           MOVE 123 TO B
           COMPUTE B ROUNDED = 999.5
               ON SIZE ERROR DISPLAY "ROUNDED OVER"
           END-COMPUTE
           DISPLAY B
           COMPUTE B ROUNDED = 999.4
               ON SIZE ERROR DISPLAY "NOT HERE"
           END-COMPUTE
           DISPLAY B
      *    One of the items takes it, the other does not.
           MOVE 1 TO B
           MOVE 1 TO F
           COMPUTE B F = 1000
               ON SIZE ERROR DISPLAY "ONE FAILED"
           END-COMPUTE
           DISPLAY B " " F
      *    Without a sign the value is stored without it.
           MOVE 1 TO C
           COMPUTE C = -5
               ON SIZE ERROR DISPLAY "C FAILED"
           END-COMPUTE
           DISPLAY C
           COMPUTE C = -1000
               ON SIZE ERROR DISPLAY "C TOO LARGE"
           END-COMPUTE
           DISPLAY C
      *    Binary items: by the digits of the picture or by the bytes,
      *    which the rules tell apart.
           MOVE 1 TO D
           COMPUTE D = 20000
               ON SIZE ERROR DISPLAY "D TOO LARGE"
           END-COMPUTE
           MOVE D TO Z
           DISPLAY Z
           MOVE 1 TO G
           COMPUTE G = -32768
               ON SIZE ERROR DISPLAY "G TOO SMALL"
           END-COMPUTE
           MOVE G TO Z
           DISPLAY Z
           MOVE 1 TO G
           COMPUTE G = 32768
               ON SIZE ERROR DISPLAY "G TOO LARGE"
           END-COMPUTE
           MOVE G TO Z
           DISPLAY Z
           STOP RUN.
