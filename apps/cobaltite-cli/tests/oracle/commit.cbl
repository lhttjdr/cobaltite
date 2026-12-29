       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACOMT.
      * Pro*COBOL with a database: COMMIT COMMENT, which ends the
      * transaction, and COMMIT and ROLLBACK FORCE, which are of an
      * in-doubt distributed transaction and leave the current one
      * (G E-11, E-56). The same with the answers of commit.toml.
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
       01 N PIC S9(9).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_TX';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_TX (A NUMBER(4)) END-EXEC.
      * COMMIT COMMENT ends the transaction as COMMIT does (G E-11).
           EXEC SQL INSERT INTO CBL_TX VALUES (1) END-EXEC.
           EXEC SQL COMMIT WORK COMMENT 'COBALTITE' END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL INSERT INTO CBL_TX VALUES (2) END-EXEC.
           EXEC SQL ROLLBACK END-EXEC.
           PERFORM SHOW-COUNT.
      * COMMIT FORCE and ROLLBACK FORCE are of an in-doubt distributed
      * transaction, not of the current one (G E-11, E-56).
           EXEC SQL INSERT INTO CBL_TX VALUES (3) END-EXEC.
           EXEC SQL COMMIT FORCE '1.2.3' END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL COMMIT FORCE '1.2.3', 12345 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ROLLBACK WORK FORCE '1.2.3' END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ROLLBACK END-EXEC.
           PERFORM SHOW-COUNT.
      * COMMENT, then RELEASE (G E-11).
           EXEC SQL DROP TABLE CBL_TX END-EXEC.
           EXEC SQL COMMIT COMMENT 'END' RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-COUNT.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_TX END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "COUNT" SHOWN-N.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
      * After an error SQLERRD(3) is undefined (G 10.2, 8-9).
           IF SQLCODE < 0
             DISPLAY "SQLCODE" SHOWN-N
           ELSE
             DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3)
           END-IF.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
