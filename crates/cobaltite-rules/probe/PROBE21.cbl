       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE21.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  D COMP-2.
       01  X REDEFINES D PIC X(8).
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           MOVE 1 TO D.
           IF X (1:2) = X'4110'
               DISPLAY 'RULE run.floating-point hexadecimal'
           ELSE IF X (1:2) = X'3FF0' OR X (7:2) = X'F03F'
               DISPLAY 'RULE run.floating-point binary'
           ELSE
               DISPLAY 'RULE run.floating-point other'.
           STOP RUN.
