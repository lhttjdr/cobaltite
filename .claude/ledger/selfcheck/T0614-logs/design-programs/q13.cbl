       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC S9(2).
       01 E PIC -9.
       01 B PIC S9(4) VALUE -100.
       PROCEDURE DIVISION.
       M.
           MOVE B TO A. MOVE A TO E. DISPLAY E "<".
           STOP RUN.
