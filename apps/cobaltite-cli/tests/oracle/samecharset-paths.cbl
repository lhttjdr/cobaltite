       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPATHS.
      * NLS_LANG AL32UTF8 (samecharset-paths.database), the character
      * set of the database, which keeps the bytes X'E38182FF' as they
      * are (Database Globalization Support Guide 19, GUID-372A5104),
      * as samecharset-bytes.cbl. Here the other ways of the bytes:
      * UPDATE and DELETE WHERE CURRENT OF a cursor at that database
      * (Pro*COBOL Programmer's Guide 10.2, 5-12), EXEC SQL VAR with
      * CHARF and STRING (4-34), Method 4 with a SQLDA,
      * and a CLOB of characters, by SELECT and LOB READ (13-15). Java
      * gets them by getBytes of the JDBC driver
      * (docs/evidence/sql.md#jdbc-bytes), a CLOB by getString, and they
      * have to be the same.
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
       01 TXT PIC X(6).
       01 FTXT PIC X(6).
           EXEC SQL VAR FTXT IS CHARF(6) END-EXEC.
       01 STXT PIC X(7).
           EXEC SQL VAR STXT IS STRING(7) END-EXEC.
       01 K PIC S9(4) COMP.
       01 N PIC S9(4) COMP.
       01 CL SQL-CLOB.
       01 AMT PIC S9(9) COMP.
       01 BUF PIC X(6).
       01 SELDSC.
          05 SQLDNUM PIC S9(9) COMP.
          05 SQLDFND PIC S9(9) COMP.
          05 SELDVAR OCCURS 1 TIMES.
             10 SELDV PIC S9(9) COMP.
             10 SELDFMT PIC S9(9) COMP.
             10 SELDVLN PIC S9(9) COMP.
             10 SELDFMTL PIC S9(4) COMP.
             10 SELDVTYP PIC S9(4) COMP.
             10 SELDI PIC S9(9) COMP.
             10 SELDH-VNAME PIC S9(9) COMP.
             10 SELDH-MAX-VNAMEL PIC S9(4) COMP.
             10 SELDH-CUR-VNAMEL PIC S9(4) COMP.
             10 SELDI-VNAME PIC S9(9) COMP.
             10 SELDI-MAX-VNAMEL PIC S9(4) COMP.
             10 SELDI-CUR-VNAMEL PIC S9(4) COMP.
             10 SELDFCLP PIC S9(9) COMP.
             10 SELDFCRCP PIC S9(9) COMP.
       01 SEL-DI PIC S9(4) COMP.
       01 SEL-DV PIC X(6).
       01 SEL-DH-VNAME PIC X(10).
       01 DYN-STATEMENT PIC X(80).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SCP';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SCP (K NUMBER(4),
             V VARCHAR2(6), C CLOB) END-EXEC.
           EXEC SQL INSERT INTO CBL_SCP VALUES (1,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF')),
             TO_CLOB(UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182'))))
             END-EXEC.
           EXEC SQL INSERT INTO CBL_SCP VALUES (2,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF')), NULL)
             END-EXEC.
           PERFORM SHOW-CODE.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_SCP MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[3] = V[1]))
           END-EXEC.
      * The cursor fetches the bytes, and the row stays the current one.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT K, V FROM CBL_SCP
             ORDER BY K FOR UPDATE END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :K, :TXT END-EXEC.
           IF TXT = X'E38182FF2020'
             DISPLAY "FETCH SAME"
           ELSE
             DISPLAY "FETCH OTHER"
           END-IF.
           EXEC SQL UPDATE CBL_SCP SET K = 11 WHERE CURRENT OF C1
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL FETCH C1 INTO :K, :TXT END-EXEC.
           EXEC SQL DELETE FROM CBL_SCP WHERE CURRENT OF C1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL SELECT COUNT(*), SUM(K) INTO :N, :K FROM CBL_SCP
           END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "ROWS" SHOWN-N.
           MOVE K TO SHOWN-N.
           DISPLAY "KEYS" SHOWN-N.
      * CHARF and STRING of EXEC SQL VAR take the bytes too.
           EXEC SQL SELECT V, V INTO :FTXT, :STXT FROM CBL_SCP END-EXEC.
           PERFORM SHOW-CODE.
           IF FTXT = X'E38182FF2020'
             DISPLAY "CHARF SAME"
           ELSE
             DISPLAY "CHARF OTHER"
           END-IF.
           IF STXT(1:4) = X'E38182FF'
             DISPLAY "STRING SAME"
           ELSE
             DISPLAY "STRING OTHER"
           END-IF.
      * Method 4: the column as CHAR (type 1) of 6 bytes into SEL-DV.
           MOVE "SELECT V FROM CBL_SCP" TO DYN-STATEMENT.
           EXEC SQL PREPARE S3 FROM :DYN-STATEMENT END-EXEC.
           EXEC SQL DECLARE M4 CURSOR FOR S3 END-EXEC.
           EXEC SQL OPEN M4 END-EXEC.
           MOVE 1 TO SQLDNUM IN SELDSC.
           MOVE 10 TO SELDH-MAX-VNAMEL(1).
           MOVE 0 TO SELDFMTL(1).
           MOVE SPACES TO SEL-DV SEL-DH-VNAME.
           CALL "SQLADR" USING SEL-DV SELDV(1).
           CALL "SQLADR" USING SEL-DH-VNAME SELDH-VNAME(1).
           CALL "SQLADR" USING SEL-DI SELDI(1).
           EXEC SQL DESCRIBE SELECT LIST FOR S3 INTO SELDSC END-EXEC.
           MOVE 1 TO SELDVTYP(1).
           MOVE 6 TO SELDVLN(1).
           EXEC SQL FETCH M4 USING DESCRIPTOR SELDSC END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE M4 END-EXEC.
           IF SEL-DV = X'E38182FF2020'
             DISPLAY "METHOD 4 SAME"
           ELSE
             DISPLAY "METHOD 4 OTHER"
           END-IF.
      * A CLOB of characters: ODPI-C gives their bytes, the JDBC driver
      * the characters, which are those bytes here.
           EXEC SQL INSERT INTO CBL_SCP VALUES (3, 'X',
             TO_CLOB(UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182'))))
             END-EXEC.
           MOVE SPACES TO TXT.
           EXEC SQL SELECT C INTO :TXT FROM CBL_SCP WHERE K = 3
           END-EXEC.
           PERFORM SHOW-CODE.
           IF TXT = X'E38182202020'
             DISPLAY "CLOB SAME"
           ELSE
             DISPLAY "CLOB OTHER"
           END-IF.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL SELECT C INTO :CL FROM CBL_SCP WHERE K = 3
           END-EXEC.
           MOVE 1 TO AMT.
           MOVE SPACES TO BUF.
           EXEC SQL LOB READ :AMT FROM :CL INTO :BUF END-EXEC.
           PERFORM SHOW-CODE.
           MOVE AMT TO SHOWN-N.
           IF BUF = X'E38182202020'
             DISPLAY "LOB READ SAME" SHOWN-N
           ELSE
             DISPLAY "LOB READ OTHER" SHOWN-N
           END-IF.
           EXEC SQL DROP TABLE CBL_SCP END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
