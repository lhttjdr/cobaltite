      * A parameter which the run does not have is not looked at by EXIT
      * PROGRAM of the program which runs first (HRLHLHPDF907).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARAMM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 9.
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING L.
           EXIT PROGRAM GIVING L.
           DISPLAY "ON".
           STOP RUN.
       END PROGRAM PARAMM.
