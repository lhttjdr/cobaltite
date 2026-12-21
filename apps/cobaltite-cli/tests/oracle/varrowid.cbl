       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAVROWI.
      * Pro*COBOL with a database: a host variable which EXEC SQL VAR
      * makes a ROWID (G 10.2, 4-7, 4-34) gets the ROWID of
      * SELECT ROWID INTO, and UPDATE and SELECT ... WHERE ROWID = take
      * it back. The same with the answers of varrowid.toml.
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
       01 RID PIC X(30).
           EXEC SQL VAR RID IS ROWID END-EXEC.
       01 V PIC X(10).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_VR';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_VR (K NUMBER(4), V VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_VR VALUES (1, 'ONE') END-EXEC.
           EXEC SQL INSERT INTO CBL_VR VALUES (2, 'TWO') END-EXEC.
           EXEC SQL SELECT ROWID INTO :RID FROM CBL_VR WHERE K = 2
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL UPDATE CBL_VR SET V = 'CHANGED' WHERE ROWID = :RID
           END-EXEC.
           MOVE SQLERRD(3) TO SHOWN-N.
           DISPLAY "UPDATED" SHOWN-N.
           EXEC SQL SELECT V INTO :V FROM CBL_VR WHERE ROWID = :RID
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "ROW " V.
           EXEC SQL DROP TABLE CBL_VR END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
