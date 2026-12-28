      $SET EXITPROGRAM"GOBACK"
      * EXIT PROGRAM reads its item in the first program too
      * (GUID-4C982429, HRLHLHPDF908).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GOESITEM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3 VALUE 8.
       PROCEDURE DIVISION.
           MOVE 9 TO T(2).
           DISPLAY "A".
           EXIT PROGRAM GIVING T(I).
           DISPLAY "B".
       END PROGRAM GOESITEM.
