      $SET RTNCODE-SIZE"2"
      * An item which only a program which called could get, in the one
      * which runs first (HRCDRHCDIR5S, HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUSW.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 F PIC S9(9) COMP-5 VALUE 6.
       PROCEDURE DIVISION.
           DISPLAY "A".
           GOBACK GIVING F.
       END PROGRAM STATUSW.
