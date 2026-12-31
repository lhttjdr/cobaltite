      * Enterprise COBOL 6.4 Language Reference, pp. 323, 324:
      * the phrase is done.
      * The arguments are not looked for: B is not there, A has no 9.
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
       01 B PIC X(3).
       PROCEDURE DIVISION USING A B.
           MOVE 9 TO N
           CALL 'NONE' USING E(N)
               ON EXCEPTION DISPLAY 'NONE' END-CALL
           CALL 'NONE' USING B
               ON EXCEPTION DISPLAY 'NONE' END-CALL
           GOBACK.
       END PROGRAM SUB.
