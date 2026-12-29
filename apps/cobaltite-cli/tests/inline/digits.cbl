      * Zoned and packed integers, which compiled programs do in their
      * code: with their signs, past the digits of the pictures, with
      * negative values for items without a sign, subscripts and
      * comparisons. The last item is not a number.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DIGITS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 U3      PIC 9(3)          VALUE 998.
       01 S3      PIC S9(3)         VALUE -998.
       01 L3      PIC S9(3) SIGN IS LEADING SEPARATE VALUE -5.
       01 T3      PIC S9(3) SIGN IS TRAILING SEPARATE VALUE 5.
       01 P5      PIC S9(5) COMP-3  VALUE -99998.
       01 Q4      PIC 9(4)  COMP-3  VALUE 9998.
       01 B2      PIC S9(4) COMP    VALUE 7.
       01 Z5      PIC S9(5) SIGN IS LEADING SEPARATE.
       01 Z4      PIC 9(4).
       01 Z7      PIC S9(7) SIGN IS LEADING SEPARATE.
       01 I       PIC 9(2).
       01 TOTAL   PIC S9(7) COMP-3  VALUE 0.
       01 X       PIC X(2)          VALUE "1:".
       01 T.
          05 E    PIC S9(3) COMP-3 OCCURS 10.
       PROCEDURE DIVISION.
           ADD 1 TO U3 S3 P5 Q4
           MOVE P5 TO Z5
           MOVE Q4 TO Z4
           DISPLAY U3 " " S3 " " Z5 " " Z4
           ADD 1 TO U3 S3 P5 Q4
           MOVE P5 TO Z5
           MOVE Q4 TO Z4
           DISPLAY U3 " " S3 " " Z5 " " Z4
           ADD 700 TO U3 Q4
           SUBTRACT 700 FROM S3
           MOVE Q4 TO Z4
           DISPLAY U3 " " S3 " " Z4
           COMPUTE S3 = S3 * 3 - 4
           COMPUTE L3 = L3 * L3 - T3
           COMPUTE T3 = U3 - 200
           DISPLAY S3 " " L3 " " T3
           MULTIPLY 1000 BY U3
           MULTIPLY S3 BY P5 GIVING TOTAL
           COMPUTE P5 = - P5 * 1000
           MOVE TOTAL TO Z7
           MOVE P5 TO Z5
           DISPLAY U3 " " Z7 " " Z5
           COMPUTE Q4 = Q4 * Q4 + B2 * B2
           MOVE Q4 TO Z4
           DISPLAY Z4
           MOVE 0 TO TOTAL
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 10
               COMPUTE E (I) = I * I - 30
           END-PERFORM
           PERFORM VARYING I FROM 10 BY -1 UNTIL I < 1
               ADD E (I) TO TOTAL
           END-PERFORM
           MOVE TOTAL TO Z7
           DISPLAY Z7
           IF E (3) < E (4) AND E (6) > 0 AND U3 NOT = 0
               DISPLAY "ORDERED"
           END-IF
           IF S3 * 2 < P5 - 700 OR Q4 >= B2
               DISPLAY "COMPUTED"
           ELSE
               DISPLAY "NOT COMPUTED"
           END-IF
           MOVE X TO U3
           ADD 1 TO U3
           DISPLAY "NOT HERE"
           STOP RUN.
