       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(4) VALUE 7.
       01 T. 02 E PIC X OCCURS 9.
       PROCEDURE DIVISION.
       M.
           IF A ** 2 > 3 DISPLAY "GT".
           MOVE "x" TO E(A - 1).
           PERFORM 2 TIMES CONTINUE END-PERFORM.
           STOP RUN.
