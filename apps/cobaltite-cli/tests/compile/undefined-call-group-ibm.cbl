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
       01 RX.
           05 G.
               10 G1 PIC X.
               10 G2 PIC 99.
           05 PIC X(3).
       01 R3 PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'G12' TO R3 WRITE R3 CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SUB' USING R1
           CALL 'SUBG' USING G
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           DISPLAY 'SUB ' A
           GOBACK.
       END PROGRAM SUB.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBG.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A.
           05 A1 PIC X.
           05 A2 PIC 99.
       PROCEDURE DIVISION USING A.
           ADD 1 TO A2 DISPLAY A1 A2
           GOBACK.
       END PROGRAM SUBG.
