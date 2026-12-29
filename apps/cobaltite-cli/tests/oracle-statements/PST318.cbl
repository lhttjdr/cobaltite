       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST318.
      * PST318: EXECUTE after a block of PL/SQL with PRAGMA
      * AUTONOMOUS_TRANSACTION and COMMIT, and after one which declares
      * such a procedure, with MODE=ANSI.
      * Expected: the statement is executed: their COMMIT ends only
      * their own transaction, and that of the program goes on, as its
      * ROLLBACK shows (PL/SQL Language Reference 19, ch. 6, Autonomous
      * Transactions, Example 6-45; Programmer's Guide 10.2, 9-10).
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
             'DROP TABLE CBL_PS318'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS318 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS318 VALUES (1, ''a'')' END-EXEC.
           EXEC SQL EXECUTE DECLARE PRAGMA AUTONOMOUS_TRANSACTION; BEGIN
             INSERT INTO CBL_PS318 VALUES (8, 'b'); COMMIT; END;
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL EXECUTE DECLARE PROCEDURE P IS PRAGMA
             AUTONOMOUS_TRANSACTION; BEGIN INSERT INTO CBL_PS318 VALUES
             (9, 'b'); COMMIT; END; BEGIN P; END; END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS318
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS318
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS318 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
