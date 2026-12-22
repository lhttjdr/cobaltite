       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISBFA5C.
      * X'FA5C' of JA16SJIS from a host variable into a database in
      * JA16SJIS, and back: with NLS_LANG in the character set of the
      * database Oracle converts nothing and keeps the bytes as they are
      * (Database Globalization Support Guide 19, GUID-372A5104), and
      * Pro*COBOL gives the host variable the bytes of the client
      * character set (Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31).
      * JA16SJIS reads X'FA5C' and X'ED40' as U+7E8A.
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
       01 DB-SET PIC X(8).
       01 TXT PIC X(2).
       01 STORED PIC X(4).
       01 BACK PIC X(2).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT VALUE INTO :DB-SET
             FROM NLS_DATABASE_PARAMETERS
             WHERE PARAMETER = 'NLS_CHARACTERSET' END-EXEC.
           DISPLAY "DATABASE " DB-SET.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_BFA5C';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_BFA5C (T VARCHAR2(10))
           END-EXEC.
           MOVE X"FA5C" TO TXT.
           EXEC SQL INSERT INTO CBL_SJIS_BFA5C VALUES (:TXT) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(T))
             INTO :STORED FROM CBL_SJIS_BFA5C END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL SELECT T INTO :BACK FROM CBL_SJIS_BFA5C END-EXEC.
           PERFORM SHOW-CODE.
           EVALUATE BACK
             WHEN X"FA5C" DISPLAY "FETCHED X'FA5C'"
             WHEN X"ED40" DISPLAY "FETCHED X'ED40'"
             WHEN OTHER DISPLAY "FETCHED OTHER BYTES"
           END-EVALUATE.
           EXEC SQL DROP TABLE CBL_SJIS_BFA5C END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
