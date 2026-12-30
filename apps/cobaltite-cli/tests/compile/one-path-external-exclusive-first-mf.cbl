      $SET MS"2"
      * LOCKING IS EXCLUSIVE of MS in one of two programs which have the
      * EXTERNAL file F, but not in the other: F is for this run alone by
      * T and not by U, and no page tells which counts. The CALL of U is
      * refused (HRLHLHPDF61F, HRLHLHPDF409).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCKING IS EXCLUSIVE.
       DATA DIVISION.
       FILE SECTION.
       FD F IS EXTERNAL.
       01 RF PIC X(3).
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           CLOSE F
           DISPLAY "BEFORE"
           CALL "U"
           DISPLAY "NOT HERE"
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. U.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE.
       DATA DIVISION.
       FILE SECTION.
       FD F IS EXTERNAL.
       01 RF PIC X(3).
       PROCEDURE DIVISION.
           GOBACK.
       END PROGRAM U.
       END PROGRAM T.
