       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST102.
      * PST102: a descriptor allocated twice. Expected: refused where it
      * runs: an error at run time, but no page says which (G 10.2,
      * 10-10).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'one' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "first" E1.
           EXEC SQL ALLOCATE DESCRIPTOR 'one' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "twice" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
