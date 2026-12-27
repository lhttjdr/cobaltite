      * CONVERTSTATUS in the file handler configuration file names the
      * program which converts the file statuses, which is not called:
      * the run is refused before its first statement (HRFLRHEXFH0V,
      * BKFHFHFSTAS007); compiled as with run.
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
