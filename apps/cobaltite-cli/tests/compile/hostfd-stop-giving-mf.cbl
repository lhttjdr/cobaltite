      $SET HOSTFD
      * STOP RUN GIVING takes its item before the implicit CLOSE
      * (HRLHLHPDFC06, HRCDRHCDIR8S).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STOPF.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat" FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR.
          05 FA PIC X(3).
          05 FB PIC S9(9) COMP-5.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE 6 TO FB.
           DISPLAY "ON".
           STOP RUN GIVING FB OF FR.
       END PROGRAM STOPF.
