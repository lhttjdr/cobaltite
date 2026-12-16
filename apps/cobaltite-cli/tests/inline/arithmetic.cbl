      * Arithmetic of binary integers, which compiled programs do in
      * their code: past the digits of the pictures and the bytes, with
      * negative values for items without a sign, subscripts and
      * comparisons. The last subscript is not within its table.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARITH.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 U2      PIC 9(4)   COMP   VALUE 9998.
       01 S2      PIC S9(4)  COMP   VALUE -9998.
       01 U4      PIC 9(9)   BINARY VALUE 999999998.
       01 S4      PIC S9(9)  COMP-4 VALUE 5.
       01 U8      PIC 9(18)  COMP   VALUE 999999999999999998.
       01 S8      PIC S9(18) COMP   VALUE -12.
       01 N2      PIC 9(4)   COMP-5 VALUE 9998.
       01 M2      PIC S9(4)  COMP-5 VALUE -3.
       01 N4      PIC 9(9)   COMP-5 VALUE 7.
       01 SMALL   PIC 99     COMP   VALUE 98.
       01 I       PIC S9(4)  COMP.
       01 J       PIC 9(4)   COMP-5.
       01 K       PIC 9(4)   COMP.
       01 TOTAL   PIC S9(9)  COMP   VALUE 0.
       01 T.
          05 E    PIC S9(4)  COMP OCCURS 10.
       01 G.
          05 R    OCCURS 3.
             10 C PIC 9(4)   COMP-5 OCCURS 4.
       PROCEDURE DIVISION.
           ADD 1 TO U2 S2 U4 U8 N2 SMALL
           DISPLAY U2 " " S2 " " U4 " " U8 " " N2 " " SMALL
           ADD 1 TO U2 S2 U4 U8 N2 SMALL
           DISPLAY U2 " " S2 " " U4 " " U8 " " N2 " " SMALL
           ADD 70000 TO U2 N2
           SUBTRACT 70000 FROM S2
           DISPLAY U2 " " S2 " " N2
           SUBTRACT 20000 FROM N2
           SUBTRACT 3 FROM SMALL
           DISPLAY N2 " " SMALL
           COMPUTE M2 = M2 * 3 - 4
           COMPUTE S4 = S4 * S4 * S4 - U2
           COMPUTE U2 = SMALL - 200
           DISPLAY M2 " " S4 " " U2
           MULTIPLY 1000 BY SMALL
           MULTIPLY S2 BY M2 GIVING TOTAL
           COMPUTE S8 = - S8 * 1000000
           COMPUTE N4 = N4 * N4 * N4 * N4 * N4 * N4 * N4 * N4
           DISPLAY SMALL " " TOTAL " " S8 " " N4
           COMPUTE N4 = N4 * N4
           COMPUTE S8 = S8 * S8 + U4 * U4
           DISPLAY N4 " " S8
           MOVE 0 TO TOTAL
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 10
               COMPUTE E (I) = I * I - 30
           END-PERFORM
           PERFORM VARYING J FROM 10 BY -1 UNTIL J < 1
               ADD E (J) TO TOTAL
           END-PERFORM
           DISPLAY TOTAL
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
               PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
                   COMPUTE C (I, K) = I * 10 + K - 1
               END-PERFORM
           END-PERFORM
           MOVE 0 TO TOTAL
           PERFORM VARYING I FROM 3 BY -1 UNTIL I = 0
               ADD C (I, I + 1) C (I, I) TO TOTAL
           END-PERFORM
           DISPLAY TOTAL " " C (2, 3)
           IF E (3) < E (4) AND E (6) > 0 AND U2 NOT = 0
               DISPLAY "ORDERED"
           END-IF
           IF S2 * 2 < M2 - 70000 OR N4 >= U8
               DISPLAY "COMPUTED"
           ELSE
               DISPLAY "NOT COMPUTED"
           END-IF
           IF SMALL = 0 OR -1 > S8
               DISPLAY "ZERO"
           END-IF
           MOVE 11 TO I
           ADD E (I) TO TOTAL
           DISPLAY "NOT HERE"
           STOP RUN.
