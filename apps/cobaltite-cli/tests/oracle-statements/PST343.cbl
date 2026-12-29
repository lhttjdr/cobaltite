       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST343.
      * PST343: a block of PL/SQL which has PRAGMA
      * AUTONOMOUS_TRANSACTION itself, a host variable and RETURN.
      * Expected: its COMMIT keeps its own row, ROLLBACK of the program
      * undoes the other one, and the host variable has the value of the
      * block (PL/SQL Language Reference 19, ch. 6, Autonomous
      * Transactions; ch. 13, AUTONOMOUS_TRANSACTION Pragma).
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
             'DROP TABLE CBL_PS343'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS343 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           MOVE 4 TO N.
           EXEC SQL INSERT INTO CBL_PS343 VALUES (1, 'a') END-EXEC.
           EXEC SQL EXECUTE DECLARE PRAGMA AUTONOMOUS_TRANSACTION; X
             NUMBER := :N; BEGIN INSERT INTO CBL_PS343 VALUES (8, 'b');
             COMMIT; :N := X + 1; IF X = 4 THEN RETURN; END IF; :N := 0;
             END; END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           MOVE N TO E1.
           DISPLAY "n" E1.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS343
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS343 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
