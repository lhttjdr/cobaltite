       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISHELD.
      * X'8790' made into U+2252 where the database holds characters:
      * a CLOB and an NVARCHAR2. Oracle gives their one code in the set
      * of NLS_LANG, X'81E0' (as tests/oracle-sjis/clob-8790.out has
      * for the CLOB), and Java, which gets the characters, gives the
      * same (T0323).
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
       01 BACK PIC X(2).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_HELD';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_HELD (C CLOB,
             N NVARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_HELD VALUES
             (TO_CLOB(UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('8790'))),
              TO_NCHAR(UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('8790'))))
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT C INTO :BACK FROM CBL_SJIS_HELD END-EXEC.
           PERFORM SHOW-CODE.
           EVALUATE BACK
             WHEN X"81E0" DISPLAY "CLOB X'81E0'"
             WHEN X"8790" DISPLAY "CLOB X'8790'"
             WHEN OTHER DISPLAY "CLOB OTHER BYTES"
           END-EVALUATE.
           EXEC SQL SELECT N INTO :BACK FROM CBL_SJIS_HELD END-EXEC.
           PERFORM SHOW-CODE.
           EVALUATE BACK
             WHEN X"81E0" DISPLAY "NVARCHAR2 X'81E0'"
             WHEN X"8790" DISPLAY "NVARCHAR2 X'8790'"
             WHEN OTHER DISPLAY "NVARCHAR2 OTHER BYTES"
           END-EVALUATE.
           EXEC SQL DROP TABLE CBL_SJIS_HELD END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
