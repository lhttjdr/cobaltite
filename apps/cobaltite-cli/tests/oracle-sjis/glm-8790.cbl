       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISGLM.
      * A message of the database with X'8790' of JA16SJIS in it, from
      * a database in JA16SJIS: with NLS_LANG in the character set of
      * the database Oracle converts nothing (Database Globalization
      * Support Guide 19, GUID-372A5104), and SQLERRMC and SQLGLM have
      * the message in bytes of the client character set (Pro*COBOL
      * Programmer's Guide 19, 8.3.4.4, 8-11).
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
       01 MSG PIC X(200).
       01 MAX-SIZE PIC S9(9) COMP VALUE 200.
       01 MSG-LEN PIC S9(9) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_GLM';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_GLM (T VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_GLM VALUES
             (UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('8790'))) END-EXEC.
           EXEC SQL EXECUTE
             DECLARE
               V VARCHAR2(10);
             BEGIN
               SELECT T INTO V FROM CBL_SJIS_GLM;
               RAISE_APPLICATION_ERROR(-20001, V);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EVALUATE SQLERRMC(12:2)
             WHEN X"8790" DISPLAY "SQLERRMC X'8790'"
             WHEN X"81E0" DISPLAY "SQLERRMC X'81E0'"
             WHEN OTHER DISPLAY "SQLERRMC OTHER BYTES"
           END-EVALUATE.
           CALL "SQLGLM" USING MSG MAX-SIZE MSG-LEN.
           EVALUATE MSG(12:2)
             WHEN X"8790" DISPLAY "SQLGLM X'8790'"
             WHEN X"81E0" DISPLAY "SQLGLM X'81E0'"
             WHEN OTHER DISPLAY "SQLGLM OTHER BYTES"
           END-EVALUATE.
           EXEC SQL DROP TABLE CBL_SJIS_GLM END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
