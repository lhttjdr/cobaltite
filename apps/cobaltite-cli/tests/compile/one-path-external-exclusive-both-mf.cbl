      $SET MS"2"
      * LOCKING IS EXCLUSIVE of MS in one of two programs which have the
      * EXTERNAL file F, LOCK MODE IS EXCLUSIVE in the other: F is for
      * this run alone by both, so it is one file, and no other OPEN can
      * have its path (HRLHLHPDF61F, HRLHLHPDF209).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCKING IS EXCLUSIVE.
           SELECT G ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F IS EXTERNAL.
       01 RF PIC X(3).
       FD G.
       01 RG PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC X(2).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           CLOSE F
           DISPLAY "BEFORE"
           CALL "U"
           OPEN INPUT F
           OPEN INPUT G
           IF S = X"3941" DISPLAY "LOCKED" ELSE DISPLAY S END-IF
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. U.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCK MODE IS EXCLUSIVE.
       DATA DIVISION.
       FILE SECTION.
       FD F IS EXTERNAL.
       01 RF PIC X(3).
       PROCEDURE DIVISION.
           GOBACK.
       END PROGRAM U.
       END PROGRAM T.
