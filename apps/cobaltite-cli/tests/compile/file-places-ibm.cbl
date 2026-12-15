       IDENTIFICATION DIVISION.
       PROGRAM-ID. FPIBM.
      * Files whose FILE STATUS, RELATIVE KEY and length of records are
      * moved by OCCURS DEPENDING ON. They are found when they are used,
      * after what the statement did before: READ sets the number of
      * occurrences, and then the status and the key.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO PLACES
               ORGANIZATION RELATIVE ACCESS DYNAMIC
               RELATIVE KEY IS RK
               FILE STATUS IS FS.
           SELECT V ASSIGN TO VARYING
               FILE STATUS IS VS.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R.
          05 N PIC 9.
          05 RD PIC X(9).
       FD V RECORD VARYING FROM 1 TO 20 DEPENDING ON VL.
       01 VR PIC X(20).
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC X OCCURS 1 TO 5 DEPENDING ON N.
          05 FS PIC XX.
          05 RK PIC 9(4).
          05 VL PIC 99.
          05 VS PIC XX.
       PROCEDURE DIVISION.
           MOVE 1 TO N.
           MOVE ALL '-' TO G.
           OPEN OUTPUT F.
           DISPLAY 'OPEN ' FS.
           MOVE '2SECOND' TO R.
           MOVE 1 TO RK.
           WRITE R.
           MOVE '4FOURTH' TO R.
           MOVE 3 TO RK.
           WRITE R.
           DISPLAY 'WRITE ' G.
           CLOSE F.
           MOVE 1 TO N.
           MOVE ALL '-' TO G.
           OPEN INPUT F.
           READ F NEXT.
           DISPLAY 'READ ' R ' ' G.
           READ F NEXT.
           DISPLAY 'READ ' R ' ' G.
           READ F NEXT AT END DISPLAY 'END ' G END-READ.
           CLOSE F.
           MOVE 1 TO N.
           MOVE 13 TO VL.
           OPEN OUTPUT V.
           MOVE 'ONE TWO THREE' TO VR.
           WRITE VR.
           MOVE 3 TO N.
           MOVE 7 TO VL.
           WRITE VR.
           CLOSE V.
           DISPLAY 'VARYING ' G.
           OPEN INPUT V.
           READ V.
           DISPLAY 'VARYING ' G ' ' VR(1:7).
           MOVE 1 TO N.
           READ V.
           DISPLAY 'VARYING ' G ' ' VR(1:7).
           CLOSE V.
           STOP RUN.
