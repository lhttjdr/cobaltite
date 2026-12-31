      * Enterprise COBOL 6.4 Language Reference, p. 320:
      * both describe the same number of character positions.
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
       01 M PIC X(8).
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           CALL 'SUB2' USING A(2:2)
           MOVE 'SUB3' TO M CALL M USING A
           GOBACK.
       END PROGRAM SUB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB2.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(2).
       PROCEDURE DIVISION USING A.
           DISPLAY 'SUB ' A
           GOBACK.
       END PROGRAM SUB2.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB3.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           DISPLAY 'SUB ' A
           GOBACK.
       END PROGRAM SUB3.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB9.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(6).
       PROCEDURE DIVISION USING A.
           DISPLAY 'SUB ' A
           GOBACK.
       END PROGRAM SUB9.
