      * CICS TS 5.3 Application Programming Reference SC34-7402,
      * p. 391: the data area is passed.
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
           EXEC CICS LINK PROGRAM('SUB2') COMMAREA(R3)
               END-EXEC
           GOBACK.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB2.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(3).
       PROCEDURE DIVISION.
           DISPLAY 'SUB2 ' DFHCOMMAREA
           EXEC CICS RETURN END-EXEC
           GOBACK.
       END PROGRAM SUB2.
