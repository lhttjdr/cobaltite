       IDENTIFICATION DIVISION.
       PROGRAM-ID. NUMBERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC S9(5)V99 VALUE -123.45.
       01 B PIC S9(4) COMP VALUE 17.
       01 C PIC 9(3)V9(4) COMP-3.
       01 D PIC ZZ,ZZ9.99-.
       01 E PIC $$$,$$9.99CR.
       01 F PIC 99 VALUE 0.
       01 G PIC S9(3) SIGN LEADING SEPARATE.
       01 H PIC X(8).
       01 Z PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           COMPUTE C ROUNDED = A / B.
           DISPLAY "C=" C.
           MOVE A TO D. DISPLAY "D=" D.
           MOVE A TO E. DISPLAY "E=" E.
           ADD 99 TO F ON SIZE ERROR MOVE 1 TO Z
               NOT ON SIZE ERROR DISPLAY "OK " F
           END-ADD.
           ADD 1 TO F ON SIZE ERROR DISPLAY "SIZE " F END-ADD.
           DIVIDE A BY Z GIVING F
               ON SIZE ERROR DISPLAY "BY ZERO"
           END-DIVIDE.
           COMPUTE G = B ** 2 - 400.
           DISPLAY "G=" G.
           MOVE G TO H. DISPLAY "H=" H.
           MULTIPLY 3 BY B GIVING A C.
           DISPLAY A " " C.
           SUBTRACT 1000 FROM B.
           DISPLAY B.
           COMPUTE A = (B + 7) * -2 / 3.
           DISPLAY A.
           IF A IS NEGATIVE AND B < 0 DISPLAY "NEG" END-IF.
           MOVE "12A" TO H.
           IF H(1:2) IS NUMERIC DISPLAY "NUM" END-IF.
           IF H IS NOT NUMERIC DISPLAY "NOT NUM" END-IF.
           INITIALIZE A B C.
           DISPLAY A B C.
           MOVE ALL "*" TO H. DISPLAY H.
           MOVE SPACES TO H. DISPLAY "[" H "]".
           STOP RUN.
