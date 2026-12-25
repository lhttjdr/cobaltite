       IDENTIFICATION DIVISION.
       PROGRAM-ID. URDQA.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "URDQA" FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 1 TO 6 DEPENDING ON L.
       01 R PIC X(6).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 L PIC 9.
       01 W PIC X(4) VALUE "four".
       01 N PIC S9(4) COMP.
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
      * READQ TS puts the 4 bytes of the item into INTO, and nothing
      * more: the rest of R keeps the marks of the shorter record.
           EXEC CICS WRITEQ TS QUEUE('URDQ') FROM(W) END-EXEC.
           MOVE 6 TO N.
           EXEC CICS READQ TS QUEUE('URDQ') INTO(R) LENGTH(N) ITEM(1)
           END-EXEC.
           DISPLAY R(1:4) "|".
           DISPLAY R.
           EXEC CICS RETURN END-EXEC.
       END PROGRAM URDQA.
