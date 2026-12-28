      $SET LEVEL78-PREC
      * LEVEL78-PREC (chq1747658133654 of Visual COBOL 11.0): the operators of a level 78 in the order of
      * arithmetic expressions from this line on, and from left to right after NOLEVEL78-PREC.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. L78.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       78 A VALUE 1 + 2 * 3.
       78 B VALUE 2 + 3 ** 2.
       78 C VALUE (6 AND 3) + 1.
       01 T.
          05 E PIC X OCCURS A.
      $SET NOLEVEL78-PREC
       78 D VALUE 1 + 2 * 3.
       78 F VALUE 2 + 3 ** 2.
       01 P PIC X(D).
       PROCEDURE DIVISION.
           MOVE ALL 'x' TO T
           MOVE ALL 'y' TO P
           DISPLAY A ' ' B ' ' C ' ' D ' ' F
           DISPLAY T '|' P
           STOP RUN.
