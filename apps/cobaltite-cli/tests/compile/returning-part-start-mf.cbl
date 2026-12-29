      * Where the part of the item after GIVING starts counts before the
      * CALL, also if it is wrong then and the program would set a right
      * one (ANSI X3.23-1985, 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTFAR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 6.
       PROCEDURE DIVISION.
           DISPLAY "A".
           CALL "GIVEPART" USING J GIVING T(J:4).
           DISPLAY "B".
           STOP RUN.
       END PROGRAM PARTFAR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVEPART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(4) VALUE "abcd".
       LINKAGE SECTION.
       01 N PIC 9.
       PROCEDURE DIVISION USING N.
           DISPLAY "CALLED".
           MOVE 5 TO N.
           GOBACK GIVING K.
       END PROGRAM GIVEPART.
