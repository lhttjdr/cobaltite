       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC S9(5) VALUE -10000.
       01 A PIC S9(4).
       01 P PIC S9(3) COMP-3.
       01 G. 02 GX PIC X(6).
       01 G2. 02 GN PIC S9(4).
       01 X4 PIC X(4).
       PROCEDURE DIVISION.
           MOVE S TO A. MOVE S TO P.
           MOVE A TO G. IF GX(4:1) = "p" DISPLAY "GROUP HAS p"
             ELSE DISPLAY "GROUP HAS " GX.
           MOVE A TO X4. DISPLAY "X4 " X4.
           IF A = "0000" DISPLAY "EQ LIT" ELSE DISPLAY "NE LIT".
           MOVE "000p" TO GX. IF A = G DISPLAY "EQ GRP" ELSE
             DISPLAY "NE GRP".
           MOVE "0000" TO GX. IF A = G DISPLAY "EQ GRP0" ELSE
             DISPLAY "NE GRP0".
           MOVE A TO GN. ADD 0 TO GN.
           IF G2 = "000p" DISPLAY "ADD 0 KEEPS" ELSE DISPLAY G2.
           MOVE A TO GN. MULTIPLY -1 BY GN.
           DISPLAY "MUL " G2.
           MOVE A TO GN. COMPUTE GN = A.
           DISPLAY "COMPUTE = " G2.
           MOVE 0 TO GN. MULTIPLY -1 BY GN. DISPLAY "MUL0 " G2.
           STOP RUN.
