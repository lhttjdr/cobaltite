      $SET MS"2"
      * LOCKING of the directive MS where two files have one path: that
      * of the OPEN, NO LOCKING, is exclusive, so that the other OPEN
      * has the status 9/065 (HRLHLHDMSO01U914). Without it a relative
      * file has AUTOMATIC (HRLHLHDMSO01U913), alone as before. What a
      * compiled program refuses, as it needs locks for the records, is
      * in locks_for_records_are_refused_in_compiled_programs.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               FILE STATUS S.
           SELECT G ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCKING IS MANUAL FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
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
           OPEN NO LOCKING I-O F
           OPEN I-O G
           IF S1 = "9" AND S2 = X"41" DISPLAY "LOCKED" END-IF
           CLOSE F
           OPEN I-O F
           DISPLAY "OPEN " S
           STOP RUN.
