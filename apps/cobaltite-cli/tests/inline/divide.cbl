      * Division by a constant, which compiled programs do in their code
      * where the rules limit the decimals of a quotient to its form: with
      * integers, with decimals, by a negative constant, in comparisons.
      * A divisor which is not a constant is left to the runtime.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DIVIDE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A       PIC S9(5)V99        VALUE -123.45.
       01 B       PIC 9(5)V99         VALUE 98765.43.
       01 C       PIC S9(4)V99 COMP   VALUE 12.34.
       01 D       PIC S9(9) COMP      VALUE 7.
       01 E       PIC S9(5)V99        VALUE 2.
       01 F       PIC S9(7)V99        VALUE 0.
       01 Z       PIC S9(9)V99.
       PROCEDURE DIVISION.
           COMPUTE A = A / 2
           DIVIDE 4 INTO B
           COMPUTE C = C / 0.5
           COMPUTE D = D / 10
           MOVE C TO Z
           DISPLAY A " " B " " Z " " D
           DIVIDE A BY 3 GIVING F
           COMPUTE E = E / 3
           COMPUTE F = A / 2 / 5
           MOVE E TO Z
           DISPLAY F " " Z " " A
           COMPUTE F = A / -2
           COMPUTE F = F + B / 1000
           DISPLAY F
           IF A / 2 < B AND C / 2 NOT = 6.17 AND D = 0
               DISPLAY "ORDERED"
           END-IF
           COMPUTE F = A / E
           DISPLAY F
           STOP RUN.
