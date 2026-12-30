       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9 VALUE 5.
       01 C PIC 9 VALUE 4.
       01 D PIC 9 VALUE 9.
       PROCEDURE DIVISION.
       M.
           IF NOT A >= C OR NOT A >= D DISPLAY "T1".
           IF A < C OR D DISPLAY "T2".
           STOP RUN.
