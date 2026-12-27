      * COBFSTATCONV without the environment variable of that name: no
      * module converts the file statuses (HRCDRHCDIR1W); compiled as
      * with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATCONV.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "none.dat" FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(10).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE"
           OPEN INPUT F
           DISPLAY "STATUS " S
           STOP RUN.
