       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAROWID.
      * Pro*COBOL with a database: a universal ROWID, of SQL-ROWID,
      * which SELECT ROWID INTO gets and UPDATE ... WHERE ROWID = takes
      * (Pro*COBOL Programmer's Guide 10.2, 4-25, 4-26), of a heap table
      * and of an index-organized table, whose ROWID is logical; and
      * one which a block of PL/SQL sets. The same with the answers of
      * rowid.toml.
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
       01 MY-ROWID SQL-ROWID.
       01 K PIC S9(4) COMP.
       01 V PIC X(10).
       01 STMT PIC X(80).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_RH';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_RI';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_RH (K NUMBER(4), V VARCHAR2(10))
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_RI (K NUMBER(4) PRIMARY KEY,
             V VARCHAR2(10)) ORGANIZATION INDEX END-EXEC.
           EXEC SQL INSERT INTO CBL_RH VALUES (1, 'ONE') END-EXEC.
           EXEC SQL INSERT INTO CBL_RH VALUES (2, 'TWO') END-EXEC.
           EXEC SQL INSERT INTO CBL_RI VALUES (1, 'ONE') END-EXEC.
           EXEC SQL INSERT INTO CBL_RI VALUES (2, 'TWO') END-EXEC.
           EXEC SQL ALLOCATE :MY-ROWID END-EXEC.
      * A heap table: a physical ROWID.
           EXEC SQL SELECT ROWID INTO :MY-ROWID FROM CBL_RH
             WHERE K = 2 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL UPDATE CBL_RH SET V = 'CHANGED'
             WHERE ROWID = :MY-ROWID END-EXEC.
           MOVE SQLERRD(3) TO SHOWN-N.
           DISPLAY "UPDATED" SHOWN-N.
           EXEC SQL SELECT K, V INTO :K, :V FROM CBL_RH
             WHERE ROWID = :MY-ROWID END-EXEC.
           DISPLAY "HEAP " K " " V.
      * An index-organized table: a logical ROWID.
           EXEC SQL SELECT ROWID INTO :MY-ROWID FROM CBL_RI
             WHERE K = 1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT K, V INTO :K, :V FROM CBL_RI
             WHERE ROWID = :MY-ROWID END-EXEC.
           DISPLAY "IOT " K " " V.
      * Set by a block, and taken by it.
           EXEC SQL EXECUTE
             BEGIN
               SELECT ROWID INTO :MY-ROWID FROM CBL_RH WHERE K = 1;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               UPDATE CBL_RH SET V = 'BY BLOCK' WHERE ROWID = :MY-ROWID;
             END;
           END-EXEC.
           EXEC SQL SELECT V INTO :V FROM CBL_RH WHERE K = 1 END-EXEC.
           DISPLAY "BLOCK " V.
      * And by a block of dynamic SQL, in USING (G 9-21).
           MOVE SPACES TO STMT.
           STRING "BEGIN UPDATE CBL_RH SET V = 'DYNAMIC'"
             " WHERE ROWID = :R; END;" DELIMITED BY SIZE INTO STMT.
           EXEC SQL PREPARE S FROM :STMT END-EXEC.
           EXEC SQL EXECUTE S USING :MY-ROWID END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT V INTO :V FROM CBL_RH WHERE K = 1 END-EXEC.
           DISPLAY "DYNAMIC " V.
           EXEC SQL FREE :MY-ROWID END-EXEC.
           EXEC SQL DROP TABLE CBL_RH END-EXEC.
           EXEC SQL DROP TABLE CBL_RI END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
