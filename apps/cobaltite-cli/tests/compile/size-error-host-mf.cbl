      $SET HOSTARITHMETIC
      * HOSTARITHMETIC (HRCDRHCDIR8C): without floating point, ** and
      * functions a DISPLAY or COMP-3 target loses its high-order
      * digits; with ** the size error is undefined
      * (yaGIFm~isanvDJYFRzN45g), and the program is refused there.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC 99 VALUE 13.
       01 P PIC 99 COMP-3 VALUE 13.
       PROCEDURE DIVISION.
           ADD 150 TO D
           DISPLAY D
           COMPUTE P = P + 150
           DISPLAY P
           COMPUTE D = D ** 3
           DISPLAY "NOT REACHED"
           STOP RUN.
