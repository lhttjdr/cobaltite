      * A part of an item as the status of the run (HRLHLHPDFC06).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STATUSX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE".
           GOBACK GIVING E(1:4).
           DISPLAY "AFTER".
       END PROGRAM STATUSX.

