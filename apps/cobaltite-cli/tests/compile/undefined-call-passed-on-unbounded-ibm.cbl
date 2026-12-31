      * Enterprise COBOL 6.4 Language Reference, p. 320:
      * asked for where the parameter is passed on.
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
       01 C PIC 9(4) COMP.
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           DISPLAY 'SUB ' A
           MOVE 3 TO C CALL 'SUB2' USING C A
           GOBACK.
       END PROGRAM SUB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB2.
       DATA DIVISION.
       LINKAGE SECTION.
       01 C PIC 9(4) COMP.
       01 A.
           05 E PIC X OCCURS 1 TO UNBOUNDED
               DEPENDING ON C.
       PROCEDURE DIVISION USING C A.
           DISPLAY 'SUB2 ' A
           GOBACK.
       END PROGRAM SUB2.
