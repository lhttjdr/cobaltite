      * Enterprise COBOL 6.4 Language Reference, p. 320, BY CONTENT:
      * the copy has the occurrences there are.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'f.out' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 2 TO 6.
       01 R.
           05 N PIC 9.
           05 T PIC X OCCURS 1 TO 5 DEPENDING ON N.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 2 TO N MOVE 'GH' TO R(2:) WRITE R CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SUB' USING BY CONTENT R
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A.
           05 M PIC 9.
           05 E PIC X OCCURS 1 TO 5 DEPENDING ON M.
       PROCEDURE DIVISION USING A.
           DISPLAY 'SUB ' A
           GOBACK.
       END PROGRAM SUB.
