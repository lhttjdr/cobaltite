      $SET RTNCODE-SIZE"2"
      * The page of 2.3 does not name RTNCODE-SIZE: the status of the
      * run is S9(9) COMP-5 (HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUSR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 F PIC S9(9) COMP-5 VALUE 6.
       PROCEDURE DIVISION.
           DISPLAY "A".
           GOBACK GIVING F.
       END PROGRAM STATUSR.
