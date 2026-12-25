       IDENTIFICATION DIVISION.
       PROGRAM-ID. UWRQK.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "UWRQK" FILE STATUS IS S.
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
      * WRITEQ TS FROM(W) changes nothing of R (WRITEQ TS, FROM option,
      * SC34-7402-00), so the marks of the rest of R stay after it.
           EXEC CICS WRITEQ TS QUEUE('UWRQ') FROM(W) END-EXEC.
           DISPLAY R(1:3) "|".
           DISPLAY R.
           EXEC CICS RETURN END-EXEC.
       END PROGRAM UWRQK.
