       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST313.
      * PST313: EXECUTE after a COMMIT which ends with ORA-02091, with
      * MODE=ANSI.
      * Expected: COMMIT gives the error; EXECUTE is refused where it
      * runs (USQ127): with MODE=ANSI no page says that the statement
      * needs no other PREPARE, nor what it gives without; the
      * transaction was rolled back (Programmer's Guide 10.2, 9-10,
      * E-55).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS313'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS313 (K NUMBER, V VARCHAR2(10)
             UNIQUE DEFERRABLE INITIALLY DEFERRED) END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS313 VALUES (9, ''z'')' END-EXEC.
           EXEC SQL INSERT INTO CBL_PS313 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS313 VALUES (2, 'a') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "commit" E1.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS313 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
