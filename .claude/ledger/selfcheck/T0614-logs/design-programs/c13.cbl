       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC S9(3) VALUE -5.
       PROCEDURE DIVISION.
       M.
           IF A < 0 AND > -9 DISPLAY "OK".
           PERFORM UNTIL NOT A < 0
           ADD 1 TO A END-PERFORM.
           IF A = 0 AND NOT A > 0 DISPLAY "ZERO".
           STOP RUN.
