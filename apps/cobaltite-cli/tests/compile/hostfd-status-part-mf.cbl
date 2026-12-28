      $SET HOSTFD
      * A part of a record whose file is not open as the status of the
      * run, where UCA041 is accepted (HRLHLHPDFC06, HRCDRHCDIR8S).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUSP.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat" FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR PIC X(8).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           DISPLAY "A".
           GOBACK GIVING FR(1:4).
       END PROGRAM STATUSP.
