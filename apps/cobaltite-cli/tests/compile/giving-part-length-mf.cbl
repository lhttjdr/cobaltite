      * A computed length which is not that of the system area
      * (HRLHLHPDF907).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LENGTHS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY "BEFORE".
           CALL "LENGTHX" GIVING R.
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM LENGTHS.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. LENGTHX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           GOBACK GIVING E(1:I).
       END PROGRAM LENGTHX.

