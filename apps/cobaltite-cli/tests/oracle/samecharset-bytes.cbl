       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORABYTES.
      * NLS_LANG AL32UTF8 (samecharset-bytes.database), the character
      * set of the database: Oracle converts nothing and keeps the bytes
      * as they are (Database Globalization Support Guide 19,
      * GUID-372A5104), also X'FF', which is no character of it, as
      * UTL_RAW stores it. The bytes come back as they are into PIC X
      * and VARCHAR host variables, cut before a character (Pro*COBOL
      * Programmer's Guide 10.2, 4-19), from VARCHAR2, CHAR and LONG,
      * by SELECT, FETCH, RETURNING and a block. ODPI-C connects in
      * that set; Java gets the bytes by getBytes of the JDBC driver
      * (docs/evidence/sql.md#jdbc-bytes), and they have to be the same.
      * X'E38182FF' goes from a host variable to the database as
      * it is too, as Java sends it as an oracle.sql.CHAR of AL32UTF8
      * there (T0323), with the two blanks of PIC X(6), which
      * PICX=CHARF, the default, keeps (Programmer's Guide 10.2,
      * 4-23; T0352).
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
       01 CUT3 PIC X(3).
       01 IND PIC S9(4) COMP.
       01 VTXT PIC X(6) VARYING.
       01 HEX PIC X(12).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_BYTES';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_BYTES (K NUMBER(4),
             V VARCHAR2(6), C CHAR(6), L LONG) END-EXEC.
           EXEC SQL INSERT INTO CBL_BYTES VALUES (1,
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF')),
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF')),
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF')))
             END-EXEC.
           PERFORM SHOW-CODE.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, V FROM CBL_BYTES MODEL
             DIMENSION BY (K) MEASURES (V) RULES (V[2] = V[1]))
           END-EXEC.
           EXEC SQL SELECT V INTO :TXT FROM CBL_BYTES END-EXEC.
           IF TXT = X'E38182FF2020'
             DISPLAY "VARCHAR2 SAME"
           ELSE
             DISPLAY "VARCHAR2 OTHER"
           END-IF.
           EXEC SQL SELECT C INTO :TXT FROM CBL_BYTES END-EXEC.
           IF TXT = X'E38182FF2020'
             DISPLAY "CHAR SAME"
           ELSE
             DISPLAY "CHAR OTHER"
           END-IF.
           EXEC SQL SELECT L INTO :TXT FROM CBL_BYTES END-EXEC.
           IF TXT = X'E38182FF2020'
             DISPLAY "LONG SAME"
           ELSE
             DISPLAY "LONG OTHER"
           END-IF.
      * Three bytes hold the character and not X'FF': the indicator has
      * the four bytes (4-19).
           EXEC SQL SELECT V INTO :CUT3:IND FROM CBL_BYTES END-EXEC.
           PERFORM SHOW-CODE.
           MOVE IND TO SHOWN-N.
           IF CUT3 = X'E38182'
             DISPLAY "CUT SAME" SHOWN-N
           ELSE
             DISPLAY "CUT OTHER" SHOWN-N
           END-IF.
           EXEC SQL SELECT V INTO :VTXT FROM CBL_BYTES END-EXEC.
           MOVE VTXT-LEN TO SHOWN-N.
           IF VTXT-ARR(1:4) = X'E38182FF'
             DISPLAY "VARCHAR SAME" SHOWN-N
           ELSE
             DISPLAY "VARCHAR OTHER" SHOWN-N
           END-IF.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT V FROM CBL_BYTES
           END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SPACES TO TXT.
           EXEC SQL FETCH C1 INTO :TXT END-EXEC.
           EXEC SQL CLOSE C1 END-EXEC.
           IF TXT = X'E38182FF2020'
             DISPLAY "FETCH SAME"
           ELSE
             DISPLAY "FETCH OTHER"
           END-IF.
           MOVE SPACES TO TXT.
           EXEC SQL UPDATE CBL_BYTES SET K = 2 RETURNING V INTO :TXT
             END-EXEC.
           PERFORM SHOW-CODE.
           IF TXT = X'E38182FF2020'
             DISPLAY "RETURNING SAME"
           ELSE
             DISPLAY "RETURNING OTHER"
           END-IF.
           MOVE SPACES TO TXT.
           EXEC SQL EXECUTE
             BEGIN SELECT V INTO :TXT FROM CBL_BYTES; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           IF TXT = X'E38182FF2020'
             DISPLAY "BLOCK SAME"
           ELSE
             DISPLAY "BLOCK OTHER"
           END-IF.
           MOVE X'E38182FF' TO TXT.
           EXEC SQL INSERT INTO CBL_BYTES (K, V) VALUES (3, :TXT)
             END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(V)) INTO :HEX
             FROM CBL_BYTES WHERE K = 3 END-EXEC.
           DISPLAY "HOST " HEX.
           EXEC SQL DROP TABLE CBL_BYTES END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
