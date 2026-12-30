      * Enterprise COBOL 6.4 Language Reference, pp. 261, 320, 429:
      * the parameter has more bytes than READ gave.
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
           MOVE 'GHI' TO R3 WRITE R3 CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SUB' USING R3 RETURNING R2
           DISPLAY R
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(6).
       01 Z PIC X(3).
       PROCEDURE DIVISION USING A RETURNING Z.
           DISPLAY 'SUB ' A MOVE 'XYZ' TO Z
           GOBACK.
       END PROGRAM SUB.
