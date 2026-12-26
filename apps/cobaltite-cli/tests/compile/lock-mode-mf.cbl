      * LOCK MODE and SHARING. A file which is open once has nobody to
      * lock out: the phrases of READ, COMMIT and ROLLBACK do nothing
      * (HRLHLHPDFB03, HRLHLHPDF808, HRLHLHPDFB06). F is EXCLUSIVE,
      * so that also two for INPUT have the status 9/065, and so has
      * OPEN WITH LOCK and SHARING WITH NO OTHER (HRLHLHPDF209,
      * HRLHLHPDFA07). SHARING of the OPEN counts first. What a compiled
      * program refuses, as it needs locks for the records, is in the
      * test locks_for_records_are_refused_in_compiled_programs.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCK MODE IS EXCLUSIVE FILE STATUS S.
           SELECT G ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               FILE STATUS S.
           SELECT H ASSIGN TO "path.dat" ORGANIZATION RELATIVE
               LOCK MODE IS MANUAL WITH LOCK ON MULTIPLE RECORDS
               FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 RF PIC X(3).
       FD G.
       01 RG PIC X(3).
       FD H.
       01 RH PIC X(3).
       WORKING-STORAGE SECTION.
       01 S.
          02 S1 PIC X.
          02 S2 PIC X.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           WRITE RF FROM "ONE"
           WRITE RF FROM "TWO"
           CLOSE F
           OPEN I-O H
           READ H NEXT RECORD WITH KEPT LOCK
           DISPLAY RH
           COMMIT
           READ H NEXT RECORD WITH NO LOCK
           DISPLAY RH
           ROLLBACK
           DISPLAY "KEPT " S
           CLOSE H
           OPEN INPUT F
           OPEN INPUT G
           IF S1 = "9" AND S2 = X"41" DISPLAY "LOCKED 1" END-IF
           CLOSE F
           OPEN INPUT G WITH LOCK
           OPEN INPUT H
           IF S1 = "9" AND S2 = X"41" DISPLAY "LOCKED 2" END-IF
           CLOSE G
           OPEN INPUT SHARING WITH NO OTHER H
           OPEN INPUT G
           IF S1 = "9" AND S2 = X"41" DISPLAY "LOCKED 3" END-IF
           CLOSE H
           OPEN INPUT SHARING WITH READ ONLY F
           OPEN INPUT SHARING WITH ALL OTHER G
           DISPLAY "READ ONLY " S
           CLOSE F
           STOP RUN.
