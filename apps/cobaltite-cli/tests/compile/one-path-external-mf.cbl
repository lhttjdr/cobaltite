      * The programs T and U have one EXTERNAL file, in one of them with
      * LOCK MODE. That counts only where another file has its path open:
      * F alone is opened, OUTPUT of G has the status 9/065 by both,
      * and I-O of G is refused, as no page tells which program counts
      * (HRLHLHPDF209; HRLHLHPDFA07).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCK MODE IS AUTOMATIC
               FILE STATUS S.
           SELECT G ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCK MODE IS AUTOMATIC
               FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F IS EXTERNAL.
       01 RF PIC X(3).
       FD G.
       01 RG PIC X(3).
       WORKING-STORAGE SECTION.
       01 S.
          02 S1 PIC X.
          02 S2 PIC X.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           WRITE RF FROM "ONE"
           CLOSE F
           CALL "U"
           OPEN I-O F
           DISPLAY "OPEN " S
           OPEN OUTPUT G
           IF S1 = "9" AND S2 = X"41" DISPLAY "LOCKED" END-IF
           OPEN I-O G
           DISPLAY "NOT HERE"
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. U.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F IS EXTERNAL.
       01 RF PIC X(3).
       WORKING-STORAGE SECTION.
       01 S.
          02 S1 PIC X.
          02 S2 PIC X.
       PROCEDURE DIVISION.
           OPEN INPUT F
           DISPLAY "IN U " S
           CLOSE F
           GOBACK.
       END PROGRAM U.
       END PROGRAM T.
