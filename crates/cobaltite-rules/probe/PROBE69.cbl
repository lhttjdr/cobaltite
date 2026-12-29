       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE69.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  D COMP-2.
       01  X REDEFINES D PIC X(8).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 0.1 TO D.
           IF X (1:1) = X'9A' OR X (8:1) = X'9A'
               DISPLAY 'RULE run.moved-floats nearest'
           ELSE IF X (1:1) = X'99' OR X (8:1) = X'99'
               DISPLAY 'RULE run.moved-floats toward-zero'
           ELSE
               DISPLAY 'RULE run.moved-floats other'.
           STOP RUN.
