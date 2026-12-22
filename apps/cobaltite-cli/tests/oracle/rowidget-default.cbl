       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAROWDF.
      * Pro*COBOL with a database: CALL "SQLROWIDGET" for the default
      * runtime context. The guide passes the figurative constant
      * NULL, "If your compiler does not allow using the figurative
      * constant NULL in a CALL statement", BY VALUE an item of
      * S9(9) COMP VALUE 0 (Pro*COBOL Programmer's Guide 10.2, 4-27).
      * IBM allows no NULL there (Enterprise COBOL 6.4 Language
      * Reference, CALL statement). The same with the answers of
      * rowidget-default.toml; OMITTED of Micro Focus, the other null
      * address, is in tests/compile/sql-oracle-rowid-default.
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
       01 NULL-CONTEXT PIC S9(9) COMP VALUE ZERO.
       01 MY-ROWID SQL-ROWID.
       01 N PIC S9(4) COMP.
       01 V PIC X(10).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_RD';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_RD (K NUMBER(4), V VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_RD VALUES (1, 'ONE') END-EXEC.
           EXEC SQL INSERT INTO CBL_RD VALUES (2, 'TWO') END-EXEC.
           EXEC SQL ALLOCATE :MY-ROWID END-EXEC.
      * The row which was inserted last, in the default context.
           CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT
                                    BY REFERENCE MY-ROWID.
           EXEC SQL UPDATE CBL_RD SET V = 'LAST' WHERE ROWID = :MY-ROWID
           END-EXEC.
           MOVE SQLERRD(3) TO SHOWN-N.
           DISPLAY "UPDATED" SHOWN-N.
           EXEC SQL SELECT V INTO :V FROM CBL_RD WHERE K = 2 END-EXEC.
           DISPLAY "ROW 2 " V.
      * The row which was updated last.
           EXEC SQL UPDATE CBL_RD SET V = 'FIRST' WHERE K = 1 END-EXEC.
           CALL "SQLROWIDGET" USING BY VALUE NULL-CONTEXT
                                    BY REFERENCE MY-ROWID.
           EXEC SQL DELETE FROM CBL_RD WHERE ROWID = :MY-ROWID END-EXEC.
           MOVE SQLERRD(3) TO SHOWN-N.
           DISPLAY "DELETED" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_RD WHERE K = 1
           END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "LEFT OF 1" SHOWN-N.
           EXEC SQL FREE :MY-ROWID END-EXEC.
           EXEC SQL DROP TABLE CBL_RD END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           STOP RUN.
