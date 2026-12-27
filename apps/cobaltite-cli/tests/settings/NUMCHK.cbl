      * ãÛîíÇä‹ÇﬁêîéöçÄñ⁄ÅBSPZERO Ç™Ç†ÇÍÇŒãÛîíÇÕ 0ÅB
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NUMCHK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 FIELD-X PIC X(5) VALUE "  12 ".
       01 FIELD-9 REDEFINES FIELD-X PIC 9(5).
       01 NEXT-9 PIC 9(5).
       01 TWO-DIGITS PIC S9(2) COMP.
       01 SHOWN PIC Z(4)9.
       PROCEDURE DIVISION.
           ADD 1 FIELD-9 GIVING NEXT-9.
           DISPLAY NEXT-9.
           MOVE FIELD-9 TO SHOWN.
           DISPLAY SHOWN.
           MOVE FIELD-9 TO TWO-DIGITS.
           MOVE TWO-DIGITS TO SHOWN.
           DISPLAY SHOWN.
           IF FIELD-9 = 120
               DISPLAY "EQUAL"
           END-IF.
           STOP RUN.
