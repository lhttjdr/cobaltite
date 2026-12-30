      * Enterprise COBOL 6.4 Language Reference, p. 206:
      * there is no most.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'f.out' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R.
           05 R1 PIC X(3).
           05 R2 PIC X(3).
       01 R3 PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       01 C PIC 9(4) COMP.
       01 L PIC 9.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'GHI' TO R MOVE 3 TO L WRITE R CLOSE F
           OPEN INPUT F
           READ F
           MOVE 3 TO C CALL 'SUB' USING C R3
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 C PIC 9(4) COMP.
       01 A.
           05 E PIC X OCCURS 1 TO UNBOUNDED
               DEPENDING ON C.
       PROCEDURE DIVISION USING C A.
           DISPLAY 'SUB ' A
           GOBACK.
       END PROGRAM SUB.
