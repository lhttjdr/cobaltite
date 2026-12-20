       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAROWGT.
      * Pro*COBOL with a database: CALL "SQLROWIDGET" gives the ROWID
      * of the last row inserted or updated in a runtime context, into
      * a universal ROWID which UPDATE and DELETE then take (Pro*COBOL
      * Programmer's Guide 10.2, 4-25 to 4-27). The same with the
      * answers of rowidget.toml.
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
       01 CTX SQL-CONTEXT.
       01 MY-ROWID SQL-ROWID.
       01 N PIC S9(4) COMP.
       01 V PIC X(10).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONTEXT ALLOCATE :CTX END-EXEC.
           EXEC SQL CONTEXT USE :CTX END-EXEC.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_RG';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_RG (K NUMBER(4), V VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_RG VALUES (1, 'ONE') END-EXEC.
           EXEC SQL INSERT INTO CBL_RG VALUES (2, 'TWO') END-EXEC.
           EXEC SQL ALLOCATE :MY-ROWID END-EXEC.
      * The row which was inserted last.
           CALL "SQLROWIDGET" USING CTX MY-ROWID.
           EXEC SQL UPDATE CBL_RG SET V = 'LAST' WHERE ROWID = :MY-ROWID
           END-EXEC.
           MOVE SQLERRD(3) TO SHOWN-N.
           DISPLAY "UPDATED" SHOWN-N.
           EXEC SQL SELECT V INTO :V FROM CBL_RG WHERE K = 2 END-EXEC.
           DISPLAY "ROW 2 " V.
      * The row which was updated last.
           EXEC SQL UPDATE CBL_RG SET V = 'FIRST' WHERE K = 1 END-EXEC.
           CALL "SQLROWIDGET" USING CTX MY-ROWID.
           EXEC SQL DELETE FROM CBL_RG WHERE ROWID = :MY-ROWID END-EXEC.
           MOVE SQLERRD(3) TO SHOWN-N.
           DISPLAY "DELETED" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_RG WHERE K = 1
           END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "LEFT OF 1" SHOWN-N.
           EXEC SQL FREE :MY-ROWID END-EXEC.
           EXEC SQL DROP TABLE CBL_RG END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CONTEXT USE DEFAULT END-EXEC.
           EXEC SQL CONTEXT FREE :CTX END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
