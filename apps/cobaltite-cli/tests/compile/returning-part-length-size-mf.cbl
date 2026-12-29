      * The length of the part is not that of what is given back
      * (HRLHLHPDF804), which is only known when the CALL is executed.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTBAD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 2.
       01 N PIC 9 VALUE 3.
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
