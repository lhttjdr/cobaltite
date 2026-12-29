       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST189.
      * PST189: PREPARE of a CREATE PROCEDURE which does not compile.
      * Expected: refused where it runs (USQ120): no manual tells what
      * SQLWARN and SQLSTATE have after a dynamic one (Programmer's
      * Guide 10.2, 6-16, 8-9; docs/using/input/databases.md).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP PROCEDURE CBL_PS189P'; EXCEPTION WHEN OTHERS THEN
             NULL; END; END-EXEC.
           DISPLAY "before".
           EXEC SQL PREPARE S1 FROM
             'CREATE PROCEDURE CBL_PS189P AS BEGIN X; END;' END-EXEC.
           DISPLAY "after".
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
