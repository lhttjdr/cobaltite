      * COBFSTATCONV, and the program sets the environment variable of
      * that name: refused there, as the module which it names is not
      * called (HRCDRHCDIR1W); compiled as with run.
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
           DISPLAY "COBFSTATCONV" UPON ENVIRONMENT-NAME
           DISPLAY "hoststat" UPON ENVIRONMENT-VALUE
           OPEN INPUT F
           DISPLAY "STATUS " S
           STOP RUN.
