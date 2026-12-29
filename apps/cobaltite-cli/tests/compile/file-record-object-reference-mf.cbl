      $SET NOP64
      * An object reference in the record area of a file is null at
      * first (HRLHLHPDF40R); a pointer has the bytes of DEFAULTBYTE.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RECOBJ.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "none.dat".
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R.
          05 A PIC X(3).
          05 O OBJECT REFERENCE.
          05 P POINTER.
          05 Z PIC X(2).
       PROCEDURE DIVISION.
           IF O = NULL DISPLAY "O NULL" END-IF.
           IF A = SPACES AND Z = SPACES DISPLAY "SPACES" END-IF.
           IF P NOT = NULL DISPLAY "P NOT NULL" END-IF.
           STOP RUN.
       END PROGRAM RECOBJ.
