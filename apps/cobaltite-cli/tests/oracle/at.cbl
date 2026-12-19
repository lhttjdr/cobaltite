       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAAT.
      * Pro*COBOL with a database: connections of their own, by AT and
      * by runtime contexts, each a session with its own transaction
      * (Pro*COBOL Programmer's Guide 10.2, 3-3 to 3-6, 12-7). The same
      * with the answers of at.toml.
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
       01 N PIC S9(4).
       01 D PIC X(10).
       01 DBN PIC X(10).
       01 CTX SQL-CONTEXT.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DECLARE DB1 DATABASE END-EXEC.
           EXEC SQL AT DB1 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_AT';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_AT (N NUMBER(4)) END-EXEC.
      * A row which the default connection has not committed is not
      * seen at DB1, which is another session.
           MOVE 1 TO N.
           EXEC SQL INSERT INTO CBL_AT VALUES (:N) END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_AT END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "DEFAULT" SHOWN-N.
           EXEC SQL AT DB1 SELECT COUNT(*) INTO :N FROM CBL_AT END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "DB1    " SHOWN-N.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL AT DB1 SELECT COUNT(*) INTO :N FROM CBL_AT END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "DB1    " SHOWN-N.
      * Each has its own NLS formats.
           EXEC SQL AT DB1 ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY'
           END-EXEC.
           EXEC SQL AT DB1 SELECT DATE '2026-12-19' INTO :D FROM DUAL
           END-EXEC.
           DISPLAY "DB1     " D.
           EXEC SQL SELECT DATE '2026-12-19' INTO :D FROM DUAL END-EXEC.
           DISPLAY "DEFAULT " D.
      * A cursor at the database of its DECLARE, by a host variable.
           MOVE "DB1" TO DBN.
           EXEC SQL AT :DBN DECLARE C1 CURSOR FOR
             SELECT N FROM CBL_AT END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "C1     " SHOWN-N.
           EXEC SQL CLOSE C1 END-EXEC.
      * At a connection which is not there: not logged on.
           MOVE "DB2" TO DBN.
           EXEC SQL AT :DBN SELECT COUNT(*) INTO :N FROM CBL_AT
           END-EXEC.
           PERFORM SHOW-CODE.
      * RELEASE ends that connection only.
           EXEC SQL AT DB1 COMMIT WORK RELEASE END-EXEC.
           EXEC SQL AT DB1 SELECT COUNT(*) INTO :N FROM CBL_AT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_AT END-EXEC.
           PERFORM SHOW-CODE.
      * A runtime context has its own connections (12-7).
           EXEC SQL CONTEXT ALLOCATE :CTX END-EXEC.
           EXEC SQL CONTEXT USE :CTX END-EXEC.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE 2 TO N.
           EXEC SQL INSERT INTO CBL_AT VALUES (:N) END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_AT END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "CONTEXT" SHOWN-N.
           EXEC SQL CONTEXT USE DEFAULT END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_AT END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "DEFAULT" SHOWN-N.
           EXEC SQL CONTEXT USE :CTX END-EXEC.
           EXEC SQL ROLLBACK WORK RELEASE END-EXEC.
           EXEC SQL CONTEXT USE DEFAULT END-EXEC.
           EXEC SQL CONTEXT FREE :CTX END-EXEC.
           EXEC SQL DROP TABLE CBL_AT END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
