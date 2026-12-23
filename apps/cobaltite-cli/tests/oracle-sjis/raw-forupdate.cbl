       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISRAWFU.
      * FOR UPDATE OF at a database in JA16SJIS, where Java wraps each
      * query so that the server gives the bytes of CHAR data (T0337):
      * OF names the tables whose rows are locked (SQL Language
      * Reference 19, SELECT, for_update_clause, GUID-CFA006CA).
      * 1. One table, OF a column which is not selected, CURRENT OF.
      * 2. Dynamic SQL with comments, one with an apostrophe and one
      *    with -- at the end, before and after FOR UPDATE.
      * 3. A join whose alias SAL is a column of the other table: OF
      *    A.SAL locks the rows of A only, which a second connection
      *    (AT DB2) sees with NOWAIT: B free, A ORA-00054. Refused in
      *    Java (raw-forupdate.java.out), where FOR UPDATE of the WITH
      *    of a join is not known to lock the same rows.
      *    DB2 connects only here: without orai18n.jar the JDBC driver
      *    fails a second logon at a database in JA16SJIS (ORA-17056).
      * With NLS_LANG in the character set of the database Oracle
      * converts nothing (Database Globalization Support Guide 19,
      * GUID-372A5104).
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
       01 SHOWN-N PIC -(8)9.
       01 SAL-N PIC S9(9) COMP.
       01 TXT PIC X(4).
       01 LOC PIC X(10).
       01 STMT PIC X(80).
       01 HEX-IN PIC X(4).
       01 HEX-OUT PIC X(8).
       01 HEX-DIGITS PIC X(16) VALUE "0123456789ABCDEF".
       01 PAIR.
          05 FILLER PIC X VALUE LOW-VALUE.
          05 PAIR-B PIC X.
       01 PAIR-N REDEFINES PAIR PIC 9(4) COMP.
       01 I PIC 9(4) COMP.
       01 H PIC 9(4) COMP.
       01 L PIC 9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_RFA';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_RFB';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_RFA
             (K NUMBER, T VARCHAR2(10), SAL NUMBER)
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_RFB
             (DK NUMBER, LOC VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_RFA VALUES (1,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182')), 100) END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_RFB VALUES (1, 'TOKYO')
           END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT T FROM CBL_SJIS_RFA WHERE K = 1 FOR UPDATE OF SAL
           END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SPACES TO TXT.
           EXEC SQL FETCH C1 INTO :TXT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE TXT TO HEX-IN.
           PERFORM SHOW-HEX.
           DISPLAY "ONE " HEX-OUT.
           EXEC SQL UPDATE CBL_SJIS_RFA SET SAL = 200
             WHERE CURRENT OF C1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL SELECT SAL INTO :SAL-N FROM CBL_SJIS_RFA
             WHERE K = 1 END-EXEC.
           MOVE SAL-N TO SHOWN-N.
           DISPLAY "SAL" SHOWN-N.
           MOVE SPACES TO STMT.
           STRING "SELECT T /* it's */ FROM CBL_SJIS_RFA "
             "WHERE K = 1 FOR UPDATE -- the end"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL PREPARE S3 FROM :STMT END-EXEC.
           EXEC SQL DECLARE C3 CURSOR FOR S3 END-EXEC.
           EXEC SQL OPEN C3 END-EXEC.
           MOVE SPACES TO TXT.
           EXEC SQL FETCH C3 INTO :TXT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE TXT TO HEX-IN.
           PERFORM SHOW-HEX.
           DISPLAY "THREE " HEX-OUT.
           EXEC SQL CLOSE C3 END-EXEC.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DECLARE C2 CURSOR FOR
             SELECT B.LOC AS SAL, A.T
             FROM CBL_SJIS_RFA A, CBL_SJIS_RFB B
             WHERE A.K = B.DK FOR UPDATE OF A.SAL
           END-EXEC.
           EXEC SQL OPEN C2 END-EXEC.
           MOVE SPACES TO LOC TXT.
           EXEC SQL FETCH C2 INTO :LOC, :TXT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE TXT TO HEX-IN.
           PERFORM SHOW-HEX.
           DISPLAY "TWO " LOC " " HEX-OUT.
           EXEC SQL DECLARE DB2 DATABASE END-EXEC.
           EXEC SQL AT DB2 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL AT DB2 SELECT LOC INTO :LOC FROM CBL_SJIS_RFB
             WHERE DK = 1 FOR UPDATE NOWAIT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL AT DB2 ROLLBACK END-EXEC.
           EXEC SQL AT DB2 SELECT SAL INTO :SAL-N FROM CBL_SJIS_RFA
             WHERE K = 1 FOR UPDATE NOWAIT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL AT DB2 ROLLBACK END-EXEC.
           EXEC SQL CLOSE C2 END-EXEC.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_RFA END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_RFB END-EXEC.
           EXEC SQL AT DB2 COMMIT WORK RELEASE END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-HEX.
           MOVE SPACES TO HEX-OUT.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             MOVE HEX-IN(I:1) TO PAIR-B
             DIVIDE PAIR-N BY 16 GIVING H REMAINDER L
             MOVE HEX-DIGITS(H + 1:1) TO HEX-OUT(I * 2 - 1:1)
             MOVE HEX-DIGITS(L + 1:1) TO HEX-OUT(I * 2:1)
           END-PERFORM.
