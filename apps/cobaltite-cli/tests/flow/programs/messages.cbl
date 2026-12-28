      * Something on each output, and then what ends the run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MESSAGES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9 VALUE 4.
       01 T.
          05 E PIC X OCCURS 3.
       PROCEDURE DIVISION.
           DISPLAY "TO THE OUTPUT".
           DISPLAY "TO THE ERRORS" UPON SYSERR.
           MOVE "X" TO T.
           DISPLAY E (A).
           DISPLAY "NOT REACHED".
           STOP RUN.
