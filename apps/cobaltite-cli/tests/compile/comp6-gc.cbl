      * COMP-6: two digits in each byte and no sign (gnucobol-layout.md).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMP6.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 A PIC 9(3) COMP-6 VALUE 123.
          05 B PIC 9(4)V9 COMP-6 VALUE 1234.5.
          05 E PIC X VALUE "*".
       01 H REDEFINES G PIC X(6).
       PROCEDURE DIVISION.
           DISPLAY A " " B.
           DISPLAY H.
           MOVE 1234 TO A. DISPLAY A.
           MOVE -56 TO A. DISPLAY A.
           ADD 900 TO A ON SIZE ERROR DISPLAY "SIZE" END-ADD.
           DISPLAY A.
           ADD 50 TO A ON SIZE ERROR DISPLAY "SIZE" END-ADD.
           DISPLAY A.
           ADD 1 TO B. DISPLAY B.
           COMPUTE B = A * 2 + B / 3. DISPLAY B.
           IF A NUMERIC DISPLAY "NUM" END-IF.
           MOVE ALL "A" TO H.
           IF A NUMERIC DISPLAY "NUM2" ELSE DISPLAY "NOT2" END-IF.
           MOVE ALL "z" TO H.
           IF A NUMERIC DISPLAY "NUM3" ELSE DISPLAY "NOT3" END-IF.
           STOP RUN.
