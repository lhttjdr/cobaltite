      * Enterprise COBOL 6.4 Language Reference, p. 19:
      * no record of the file is shorter.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'f.out' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD CONTAINS 6.
       01 R.
           05 RA PIC X(3).
           05 RB PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'GHIJKL' TO R WRITE R CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SUB' USING RA
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P POINTER.
       LINKAGE SECTION.
       01 A PIC X(3).
       PROCEDURE DIVISION USING A.
           SET P TO ADDRESS OF A DISPLAY 'SUB ' A
           GOBACK.
       END PROGRAM SUB.
