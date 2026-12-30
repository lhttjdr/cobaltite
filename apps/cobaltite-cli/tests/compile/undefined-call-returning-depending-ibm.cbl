      * Enterprise COBOL 6.4 Language Reference, p. 206:
      * the item gets as many occurrences as its number tells.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'f.out' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6.
       01 R.
           05 R1 PIC X.
           05 G.
               10 T PIC X OCCURS 1 TO 5 DEPENDING ON C.
       01 RR PIC X(6).
       01 R3 PIC X.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       01 C PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'G' TO R3 WRITE R3 CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SUB' RETURNING G
           DISPLAY R(1:3)
           DISPLAY RR
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 Z PIC X(5).
       PROCEDURE DIVISION RETURNING Z.
           MOVE 'XYVWU' TO Z
           GOBACK.
       END PROGRAM SUB.
