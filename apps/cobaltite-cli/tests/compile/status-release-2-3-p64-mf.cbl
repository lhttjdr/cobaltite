      $SET P64
      * Before 3.0 an item with the length of the system area, which has
      * 8 bytes with P64, is the status of the run too (HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUSL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 L PIC S9(18) COMP-5 VALUE 4294967304.
       PROCEDURE DIVISION.
           DISPLAY "A".
           GOBACK GIVING L.
       END PROGRAM STATUSL.
