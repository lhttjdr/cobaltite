       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAANSI.
      * NLS_LANG AL32UTF8 (samecharset-ansi.database), the character
      * set of the database, which keeps the bytes X'E38182FF' as they
      * are (Database Globalization Support Guide 19, GUID-372A5104):
      * FETCH INTO an ANSI descriptor and GET DESCRIPTOR DATA give
      * them as they are, in Java by getBytes of the JDBC driver
      * (docs/evidence/sql.md#jdbc-bytes).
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
       01 SDSC PIC X(6) VALUE "SELDSC".
       01 SELDATA PIC X(6).
       01 SELTYP PIC S9(4) COMP VALUE 1.
       01 SELLEN PIC S9(4) COMP VALUE 6.
       01 SELIND PIC S9(4) COMP.
       01 DYN-STATEMENT PIC X(80).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SCA';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SCA (K NUMBER(4), V VARCHAR2(6))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SCA VALUES (1,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF'))) END-EXEC.
           PERFORM SHOW-CODE.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_SCA MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR :SDSC WITH MAX 20 END-EXEC.
           MOVE "SELECT V FROM CBL_SCA" TO DYN-STATEMENT.
           EXEC SQL PREPARE S1 FROM :DYN-STATEMENT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL DESCRIBE OUTPUT S1 USING DESCRIPTOR :SDSC END-EXEC.
           EXEC SQL SET DESCRIPTOR :SDSC VALUE 1
             TYPE = :SELTYP, LENGTH = :SELLEN END-EXEC.
           EXEC SQL FETCH C1 INTO DESCRIPTOR :SDSC END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO SELDATA.
           EXEC SQL GET DESCRIPTOR :SDSC VALUE 1
             :SELDATA = DATA, :SELIND = INDICATOR END-EXEC.
           MOVE SELIND TO SHOWN-N.
           IF SELDATA = X'E38182FF2020'
             DISPLAY "DESCRIPTOR SAME" SHOWN-N
           ELSE
             DISPLAY "DESCRIPTOR OTHER" SHOWN-N
           END-IF.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL DEALLOCATE DESCRIPTOR :SDSC END-EXEC.
           EXEC SQL DROP TABLE CBL_SCA END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
