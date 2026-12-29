      * A currency string which is not in ASCII, as in the tutorial
      * on JSON GENERATE (abk1742952287635): the
      * bytes are those of the source (HRLHLHPDF205, HRLHLHPDF40G).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CURRENCY.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CURRENCY SIGN IS "€" WITH PICTURE SYMBOL "Q".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E PIC Q99,999.
       01 F PIC QQQ,QQ9.99.
       01 N PIC 9(5).
       PROCEDURE DIVISION.
           MOVE 40000 TO E.
           MOVE 1234.5 TO F.
           DISPLAY E "|" F.
           MOVE E TO N.
           DISPLAY N.
           STOP RUN.
