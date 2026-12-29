       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPTRAN.
      * Pro*COBOL with a database: a block which ends with an error
      * leaves nothing of what it changed; CREATE PROCEDURE commits
      * (SQL Language Reference 19, COMMIT); one which does not
      * compile is a warning (G 10.2, 6-16, 8-9); a block converts by
      * the territory of NLS_LANG and by ALTER SESSION. The same with
      * the interpreter of PL/SQL beside the database.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN.
             10 SQLWARN0 PIC X.
             10 SQLWARN1 PIC X.
             10 SQLWARN2 PIC X.
             10 SQLWARN3 PIC X.
             10 SQLWARN4 PIC X.
             10 SQLWARN5 PIC X.
             10 SQLWARN6 PIC X.
             10 SQLWARN7 PIC X.
          05 SQLEXT PIC X(8).
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 TXT PIC X(20).
       01 N PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * A table of the run before, if any: its error is not shown.
           EXEC SQL DROP TABLE CBL_PT END-EXEC.
           EXEC SQL DROP PROCEDURE CBL_PTP END-EXEC.
           EXEC SQL CREATE TABLE CBL_PT (N NUMBER) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL INSERT INTO CBL_PT VALUES (1) END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_PT VALUES (2);
               RAISE_APPLICATION_ERROR(-20001, 'STOP');
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM SHOW-ROWS.
           EXEC SQL CREATE PROCEDURE CBL_PTP IS
             BEGIN
               INSERT INTO CBL_PT VALUES (3);
               RAISE ZERO_DIVIDE;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ROLLBACK END-EXEC.
           PERFORM SHOW-ROWS.
           EXEC SQL CALL CBL_PTP() END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM SHOW-ROWS.
           EXEC SQL CREATE OR REPLACE PROCEDURE CBL_PTP IS
             BEGIN
               NOWHERE;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "WARNING " SQLWARN0 SQLWARN5.
           EXEC SQL CALL CBL_PTP() END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP PROCEDURE CBL_PTP END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM CONVERT.
           EXEC SQL ALTER SESSION SET NLS_TERRITORY = GERMANY
             END-EXEC.
           PERFORM CONVERT.
           EXEC SQL DROP TABLE CBL_PT END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-ROWS.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_PT END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "ROWS" SHOWN-N.
       CONVERT.
           EXEC SQL EXECUTE
             BEGIN
               :TXT := DATE '2024-01-31' || ' ' || 1.5;
             END;
           END-EXEC.
           DISPLAY "TEXT " TXT.
