      * RETURNING of a CALL into items which are not numbers, with the
      * standard call convention (HRLHLHPDF804, HRLHLHPDF907,
      * HRLHLHPDF620S007, HRLHLHPDF620S008).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NONNUM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(4) VALUE "old".
       01 S PIC X(3) VALUE "old".
       01 E PIC X/XX.
       01 G.
          05 G1 PIC X.
          05 G2 PIC X(3).
       01 R PIC S9(9) COMP-5.
       01 N PIC 9(3).
       01 NAM PIC X(8) VALUE "GIVETEXT".
       PROCEDURE DIVISION.
           MOVE 3 TO RETURN-CODE.
           CALL "HEADTEXT" RETURNING T.
           DISPLAY "T [" T "]".
           CALL "HEADTEXT" GIVING INTO G.
           DISPLAY "G [" G1 "][" G2 "]".
           CALL "HEADEDIT" RETURNING E.
           DISPLAY "E [" E "]".
           CALL "GIVETEXT" GIVING T.
           DISPLAY "T [" T "]".
           CALL NAM GIVING G.
           DISPLAY "G [" G1 "][" G2 "]".
           MOVE RETURN-CODE TO N.
           DISPLAY "RC " N.
           MOVE 0 TO RETURN-CODE.
           MOVE "HEADTEXT" TO NAM.
           CALL NAM RETURNING T.
           DISPLAY "T [" T "]".
           CALL NAM RETURNING S.
           DISPLAY "not here".
           STOP RUN.
       END PROGRAM NONNUM.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. HEADTEXT.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LT PIC X(4).
       PROCEDURE DIVISION RETURNING LT.
           MOVE 9 TO RETURN-CODE.
           MOVE "ab" TO LT.
           GOBACK.
       END PROGRAM HEADTEXT.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. HEADEDIT.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LE PIC X/XX.
       PROCEDURE DIVISION RETURNING LE.
           MOVE "abc" TO LE.
           GOBACK.
       END PROGRAM HEADEDIT.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVETEXT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(4) VALUE "wxyz".
       PROCEDURE DIVISION.
           GOBACK GIVING K.
       END PROGRAM GIVETEXT.
