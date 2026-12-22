       IDENTIFICATION DIVISION.
       PROGRAM-ID. UWRQL.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "UWRQL" FILE STATUS IS S.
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
      * With LENGTH, WRITEQ TS sends only that many bytes of FROM
      * (WRITEQ TS, p. 864 of SC34-7402-00): the 3 of the record.
           MOVE 3 TO N.
           EXEC CICS WRITEQ TS QUEUE('UWRQ') FROM(R) LENGTH(N) END-EXEC.
           DISPLAY "SENT".
           MOVE 4 TO N.
           EXEC CICS WRITEQ TS QUEUE('UWRQ') FROM(R) LENGTH(N) END-EXEC.
           DISPLAY "NOT HERE".
           EXEC CICS RETURN END-EXEC.
       END PROGRAM UWRQL.
