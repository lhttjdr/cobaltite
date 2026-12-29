      * A subscript of an argument which the program does not use:
      * the run ends at the CALL (ANSI X3.23-1985 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARGSUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T.
          05 E PIC X(4) OCCURS 3 VALUE "abcd".
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           CALL "UNUSED" USING E(I).
           MOVE 4 TO I.
           DISPLAY "BEFORE".
           CALL "UNUSED" USING E(I).
           DISPLAY "AFTER".
           STOP RUN.
       END PROGRAM ARGSUB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNUSED.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(4).
       PROCEDURE DIVISION USING K.
           DISPLAY "CALLED".
           GOBACK.
       END PROGRAM UNUSED.
