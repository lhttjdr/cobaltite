       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST252.
      * PST252: a LOCAL and a GLOBAL descriptor of one name. Expected:
      * two descriptors: the second ALLOCATE is 0; after DEALLOCATE of
      * the LOCAL one it is SQL-02145, the GLOBAL one stays (Database
      * Error Messages 19, 154-7; Programmer's Guide 10.2, 10-9 to
      * 10-11).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 CNT PIC S9(9) COMP VALUE 1.
       01 VAL PIC S9(9) COMP VALUE 1.
       01 NUL PIC S9(9) COMP VALUE 0.
       01 NEG PIC S9(9) COMP VALUE -1.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR GLOBAL 'd' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "global" E1.
           EXEC SQL ALLOCATE DESCRIPTOR LOCAL 'd' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "local" E1.
           EXEC SQL DEALLOCATE DESCRIPTOR LOCAL 'd' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "free" E1.
           EXEC SQL SET DESCRIPTOR LOCAL 'd' COUNT = :CNT END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "set local" E1.
           EXEC SQL SET DESCRIPTOR GLOBAL 'd' COUNT = :CNT END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "set global" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
