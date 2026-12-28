      * A declarative reads the status which the statement gave.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUSES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "NOT-THERE.DAT" FILE STATUS IS ST.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       WORKING-STORAGE SECTION.
       01 ST PIC XX.
       PROCEDURE DIVISION.
       DECLARATIVES.
       D SECTION.
           USE AFTER STANDARD ERROR PROCEDURE ON F.
       D-1.
           DISPLAY ST.
       END DECLARATIVES.
       MAIN SECTION.
       MAIN-1.
           OPEN INPUT F.
           STOP RUN.
