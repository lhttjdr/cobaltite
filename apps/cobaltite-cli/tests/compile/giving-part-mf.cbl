      * A part of an item after GIVING (HRLHLHPDF907, HRLHLHPDF908).
      * EXIT PROGRAM in the first program reads nothing.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       01 R PIC X(4).
       01 Q USAGE POINTER.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING E(1:I).
           CALL "PART0" GIVING R.
           DISPLAY R.
           CALL "PART1" GIVING R.
           DISPLAY R.
           CALL "PART2" GIVING R.
           DISPLAY R.
           CALL "PART3" GIVING R.
           DISPLAY R.
           CALL "PART4" GIVING R.
           DISPLAY R.
           CALL "PART5" GIVING R.
           DISPLAY R.
           CALL "PARTP" GIVING Q.
           IF Q = NULL DISPLAY "NULL".
           STOP RUN RETURNING ZERO.
       END PROGRAM PARTS.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART0.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING E(1:4).
       END PROGRAM PART0.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           GOBACK GIVING E(I:4).
       END PROGRAM PART1.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING E(5:).
       END PROGRAM PART2.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           GOBACK GIVING E(I + 2:).
       END PROGRAM PART3.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART4.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           EXIT PROGRAM GIVING E(2:N).
       END PROGRAM PART4.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. PART5.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           GOBACK GIVING T(2)(3:4).
       END PROGRAM PART5.


       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 99 VALUE 3.
       01 N PIC 99 VALUE 4.
       01 E PIC X(8) VALUE 'abcdefgh'.
       01 G.
          05 T PIC X(6) OCCURS 3 VALUE 'uvwxyz'.
       01 P USAGE POINTER.
       PROCEDURE DIVISION.
           SET P TO NULL.
           GOBACK GIVING P.
       END PROGRAM PARTP.

