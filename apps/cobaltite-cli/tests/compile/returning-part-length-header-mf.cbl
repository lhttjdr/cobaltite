      * The length of the part is not that of the item after RETURNING
      * of the header (HRLHLHPDF620S007, HRLHLHPDF804).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTBAD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 2.
       01 N PIC 9 VALUE 3.
       PROCEDURE DIVISION.
           DISPLAY "A".
           CALL "HEADPART" USING J N GIVING T(J:N).
           DISPLAY "BACK".
           STOP RUN.
       END PROGRAM PARTBAD.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HEADPART.
       DATA DIVISION.
       LINKAGE SECTION.
       01 JX PIC 9.
       01 NX PIC 9.
       01 LV PIC X(4).
       PROCEDURE DIVISION USING JX NX RETURNING LV.
           DISPLAY "CALLED".
           MOVE 1 TO JX.
           MOVE 2 TO NX.
           MOVE "wxyz" TO LV.
           GOBACK.
       END PROGRAM HEADPART.
