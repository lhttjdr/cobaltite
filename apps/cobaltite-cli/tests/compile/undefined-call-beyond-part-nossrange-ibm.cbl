       CBL NOSSRANGE
      * ours: a part and a subscript are always looked at.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'f.out' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 6.
       01 R.
           05 R1 PIC X(3).
           05 R2 PIC X(3).
       01 R3 PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'GHIJKL' TO R WRITE R CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SUB' USING R3
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9.
       LINKAGE SECTION.
       01 A.
           05 E PIC X OCCURS 3.
       PROCEDURE DIVISION USING A.
           DISPLAY 'IN'
           MOVE 5 TO N DISPLAY 'SUB ' A(1:N)
           GOBACK.
       END PROGRAM SUB.
