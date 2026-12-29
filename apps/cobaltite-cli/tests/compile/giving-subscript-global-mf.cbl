      * The item after GIVING of a CALL without arguments: the program
      * changes the subscript, a GLOBAL or an EXTERNAL item. It counts as
      * it was before the CALL (ANSI X3.23-1985, 4.3.8, page IV-18),
      * also for a group with an OCCURS DEPENDING ON.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GSUBGLOB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T PIC S9(9) COMP-5 OCCURS 3.
       01 D.
          05 V OCCURS 3.
             10 N PIC 9.
             10 C PIC X OCCURS 1 TO 3 DEPENDING ON K.
       01 R REDEFINES D PIC X(12).
       01 K PIC 9 VALUE 3.
       01 I PIC 9 IS GLOBAL.
       01 X PIC 9 IS EXTERNAL.
       PROCEDURE DIVISION.
           PERFORM FILL-T.
           CALL "SUBG" GIVING T(I).
           DISPLAY T(1) T(2) T(3) " " I.
           PERFORM FILL-T.
           CALL "SUBX" GIVING T(X).
           DISPLAY T(1) T(2) T(3) " " X.
           PERFORM FILL-T.
           CALL "SUBH" GIVING V(I).
           DISPLAY R " " I.
           PERFORM FILL-T.
           CALL "SUBY" GIVING V(X).
           DISPLAY R " " X.
           STOP RUN.
       FILL-T.
           MOVE 1 TO T(1) MOVE 2 TO T(2) MOVE 3 TO T(3).
           MOVE ALL "-" TO R.
           MOVE 2 TO I MOVE 2 TO X.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBG.
       PROCEDURE DIVISION.
           MOVE 3 TO I.
           GOBACK GIVING 7.
       END PROGRAM SUBG.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBH.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(4) VALUE "7abc".
       PROCEDURE DIVISION.
           MOVE 3 TO I.
           GOBACK GIVING W.
       END PROGRAM SUBH.
       END PROGRAM GSUBGLOB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC 9 IS EXTERNAL.
       PROCEDURE DIVISION.
           MOVE 3 TO X.
           GOBACK GIVING 7.
       END PROGRAM SUBX.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBY.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC 9 IS EXTERNAL.
       01 W PIC X(4) VALUE "7abc".
       PROCEDURE DIVISION.
           MOVE 3 TO X.
           GOBACK GIVING W.
       END PROGRAM SUBY.
