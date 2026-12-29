       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSM.
      * A length beyond 8 bytes in an item of 9 bytes ends the
      * program at the command (HRLHLHCLANU943).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 L PIC 9(20) COMP-5.
       01 REC PIC X(5) VALUE SPACES.
       PROCEDURE DIVISION.
           DISPLAY "STARTED"
           MOVE 18446744073709551616 TO L
           EXEC CICS READQ TS QUEUE('OLD') INTO(REC) LENGTH(L)
           END-EXEC
           IF L = 3 DISPLAY REC "READ" END-IF
           EXEC CICS RETURN END-EXEC.
