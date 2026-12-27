      * COBFSTATCONV with the environment variable of that name in the
      * description of the input: the module which it names is not
      * called, so the run is refused before its first statement
      * (HRCDRHCDIR1W); compiled as with run.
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
