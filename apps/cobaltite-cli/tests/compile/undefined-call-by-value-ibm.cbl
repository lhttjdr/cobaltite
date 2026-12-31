      * Enterprise COBOL 6.4 Language Reference, p. 322, BY VALUE.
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
           05 N9 PIC S9(4) COMP-5.
           05 PIC X(4).
       01 R3.
           05 M9 PIC S9(4) COMP-5.
           05 PIC X.
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 7 TO M9 WRITE R3 CLOSE F
           OPEN INPUT F
           READ F
           CALL 'SUB' USING BY VALUE N9
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC S9(4) COMP-5.
       PROCEDURE DIVISION USING BY VALUE A.
           IF A = 7 DISPLAY 'SEVEN' END-IF
           GOBACK.
       END PROGRAM SUB.
