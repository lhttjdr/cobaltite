      * The length of the part is out of range before the CALL, which
      * the program would change (ANSI X3.23-1985, 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTBAD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 5.
       01 N PIC 9 VALUE 6.
       PROCEDURE DIVISION.
           DISPLAY "A".
           CALL "GIVEPART" USING J N GIVING T(J:N).
           DISPLAY "BACK".
           STOP RUN.
       END PROGRAM PARTBAD.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GIVEPART.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC X(4) VALUE "abcd".
       LINKAGE SECTION.
       01 JX PIC 9.
       01 NX PIC 9.
       PROCEDURE DIVISION USING JX NX.
           DISPLAY "CALLED".
           MOVE 1 TO JX.
           MOVE 2 TO NX.
           GOBACK GIVING K.
       END PROGRAM GIVEPART.
