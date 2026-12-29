      * The part has to have the size of what is given back
      * (HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTSHRT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           DISPLAY "A".
           CALL "GIVEPART" USING J GIVING T(2:3).
           DISPLAY "B".
           STOP RUN.
       END PROGRAM PARTSHRT.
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
