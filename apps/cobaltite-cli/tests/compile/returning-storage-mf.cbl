      * The item of RETURNING of the header is the storage of the item
      * after RETURNING of the CALL (HRLHLHDPF602, HRLHLHPDF307): a
      * program which does not set it finds its value and leaves it,
      * one which reads it first, two calls, recursion, the same item
      * after USING, an occurrence whose subscript the program
      * changes, and a group with an OCCURS DEPENDING ON.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STORAGE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(4) VALUE "old".
       01 E PIC X/XX.
       01 R PIC 9(5) VALUE 11.
       01 K PIC S9(5) COMP-3 VALUE -77.
       01 C PIC S9(9) COMP-5 VALUE 123.
       01 X PIC X(5) VALUE "a b".
       01 Z REDEFINES X PIC 9(5).
       01 G.
          05 OC PIC 9(3) OCCURS 3.
       01 V.
          05 V1 PIC X.
          05 V2 PIC X OCCURS 1 TO 3 DEPENDING ON N.
       01 N PIC 9(3) VALUE 1.
       01 I PIC 9(3) VALUE 2.
       01 A PIC 9(3) VALUE 2.
       01 S PIC 9(3) VALUE 50.
       01 NAM PIC X(8) VALUE "ADDS".
       PROCEDURE DIVISION.
           CALL "KEEPT" RETURNING T.
           DISPLAY "T [" T "]".
           MOVE "old" TO E.
           CALL "KEEPE" RETURNING E.
           DISPLAY "E [" E "]".
           CALL "KEEPK" RETURNING K.
           IF K = -77 DISPLAY "K kept" END-IF.
           CALL "KEEPC" RETURNING C.
           IF C = 123 DISPLAY "C kept" END-IF.
           CALL "KEEPR" RETURNING Z.
           DISPLAY "X [" X "]".
           CALL "ADDS" USING A RETURNING R.
           CALL NAM RETURNING R.
           DISPLAY "R " R.
           CALL "BOTH" USING R RETURNING R.
           DISPLAY "R " R.
           MOVE "001002003" TO G.
           CALL "OCCUR" USING I RETURNING OC (I).
           DISPLAY "G " G " " I.
           CALL "SETT" RETURNING V.
           MOVE 3 TO N.
           DISPLAY "V [" V "]".
           CALL "DOWN" USING A RETURNING S.
           DISPLAY "S " S.
           STOP RUN.
       END PROGRAM STORAGE.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEEPT.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(4).
       PROCEDURE DIVISION RETURNING L.
           DISPLAY "KEEPT [" L "]".
           GOBACK.
       END PROGRAM KEEPT.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEEPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X/XX.
       PROCEDURE DIVISION RETURNING L.
           DISPLAY "KEEPE [" L "]".
           GOBACK.
       END PROGRAM KEEPE.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEEPK.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC S9(5) COMP-3.
       PROCEDURE DIVISION RETURNING L.
           GOBACK.
       END PROGRAM KEEPK.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEEPC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION RETURNING L.
           IF L = 123 DISPLAY "KEEPC 123" END-IF.
           GOBACK.
       END PROGRAM KEEPC.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEEPR.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9(5).
       PROCEDURE DIVISION RETURNING L.
           GOBACK.
       END PROGRAM KEEPR.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADDS.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9(5).
       01 P PIC 9(3).
       PROCEDURE DIVISION USING P RETURNING L.
           ADD 1 TO L.
           DISPLAY "ADDS " L.
           GOBACK.
       END PROGRAM ADDS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. BOTH.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9(5).
       01 P PIC 9(5).
       PROCEDURE DIVISION USING P RETURNING L.
           MOVE 5 TO L.
           ADD 1 TO P.
           DISPLAY "BOTH " L.
           GOBACK.
       END PROGRAM BOTH.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. OCCUR.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9(3).
       01 P PIC 9(3).
       PROCEDURE DIVISION USING P RETURNING L.
           MOVE 3 TO P.
           ADD 40 TO L.
           GOBACK.
       END PROGRAM OCCUR.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETT.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE "wxyz" TO L.
           GOBACK.
       END PROGRAM SETT.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. DOWN.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 K PIC 9(3).
       LINKAGE SECTION.
       01 P PIC 9(3).
       01 L PIC 9(3).
       PROCEDURE DIVISION USING P RETURNING L.
           DISPLAY "DOWN " P " " L.
           IF P = 0 GOBACK END-IF.
           SUBTRACT 1 FROM P.
           MOVE P TO K.
           CALL "DOWN" USING P RETURNING K.
           ADD K TO L.
           DISPLAY "UP " L.
           GOBACK.
       END PROGRAM DOWN.
