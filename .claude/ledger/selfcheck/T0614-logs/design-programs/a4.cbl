       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(4) VALUE 7.
       01 B PIC 9(4) VALUE 2.
       PROCEDURE DIVISION.
       M.
           IF A / B > 3 DISPLAY "GT".
           STOP RUN.
