      $SET RTNCODE-SIZE"2"
      * An item which only the system could get, in a program which was
      * called (HRLHLHPDF804, HRCDRHCDIR5S).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZEM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           DISPLAY "A".
           CALL "SIZES" GIVING R.
           DISPLAY "NO".
           STOP RUN.
       END PROGRAM SIZEM.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SIZES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC S9(4) COMP-5 VALUE 6.
       PROCEDURE DIVISION.
           GOBACK GIVING S.
       END PROGRAM SIZES.
