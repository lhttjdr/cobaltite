       IDENTIFICATION DIVISION.
       PROGRAM-ID. CIRCM.
      * A program which has a circular table only after USING: its
      * length is not needed (HRLHLHPDF40F).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC X(5) VALUE "33333".
       PROCEDURE DIVISION.
           CALL "CIRCN" USING G.
           DISPLAY "BACK " G.
           STOP RUN.
       END PROGRAM CIRCM.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CIRCN.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A.
          02 B PIC 9 OCCURS 1 TO 5 DEPENDING ON A.
       PROCEDURE DIVISION USING A.
           DISPLAY "RUNS".
           GOBACK.
       END PROGRAM CIRCN.
