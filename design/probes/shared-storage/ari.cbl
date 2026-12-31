       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           CALL "ARR" USING Z
           GOBACK.
       END PROGRAM ARM.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARR RECURSIVE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC 9(4) VALUE 5.
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 LO PIC X.
       LINKAGE SECTION.
       01 P PIC 9(4).
       PROCEDURE DIVISION USING P.
           ADD 1 TO D
           IF D = 1
              CALL "ARR" USING W
              DISPLAY "[" W "]"
           ELSE
              ADD 1 TO P
              MOVE P TO W
              ADD P TO W
           END-IF
           GOBACK.
       END PROGRAM ARR.
