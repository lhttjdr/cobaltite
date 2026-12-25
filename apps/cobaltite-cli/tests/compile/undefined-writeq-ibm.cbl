       IDENTIFICATION DIVISION.
       PROGRAM-ID. UWRQA.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "UWRQ" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(4) VALUE "four".
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CA PIC X(4).
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           MOVE "ABC" TO R.
           MOVE 3 TO L.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
      * WRITEQ TS gets the data of FROM (WRITEQ TS, FROM option, CICS
      * TS 5.3 Application Programming Reference, SC34-7402-00): the
      * rest of R, which the shorter record left undefined, is used.
           EXEC CICS WRITEQ TS QUEUE('UWRQ') FROM(R) END-EXEC.
           DISPLAY "NOT HERE".
           EXEC CICS RETURN END-EXEC.
       END PROGRAM UWRQA.
