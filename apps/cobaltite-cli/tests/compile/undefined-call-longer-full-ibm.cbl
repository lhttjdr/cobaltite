      * Enterprise COBOL 6.4 Language Reference, p. 429:
      * the record is full, and what is after it belongs to another
      * file.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'f.out' FILE STATUS S.
           SELECT G ASSIGN TO 'g.out' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 6.
       01 R.
           05 R1 PIC X(3).
           05 R2 PIC X(3).
       01 R3 PIC X(3).
       FD G RECORD VARYING FROM 3 TO 90.
       01 Q PIC X(90).
       01 Q3 PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'GHIJKL' TO R WRITE R CLOSE F
           OPEN INPUT F
           READ F
           OPEN OUTPUT G MOVE 'GHI' TO Q3 WRITE Q3 CLOSE G
           OPEN INPUT G READ G
           CALL 'SUB' USING R3
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(90).
       PROCEDURE DIVISION USING A.
           DISPLAY 'SUB ' A(1:6)
           GOBACK.
       END PROGRAM SUB.
