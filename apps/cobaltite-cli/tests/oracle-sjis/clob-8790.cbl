       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISCLOB.
      * X'8790' of JA16SJIS from a host variable into a CLOB column of
      * a database in JA16SJIS, and back: with NLS_LANG in the
      * character set of the database Oracle converts nothing
      * (Database Globalization Support Guide 19, GUID-372A5104), and
      * the bytes of the client character set go to the CLOB as they
      * are (Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31).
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
       01 TXT PIC X(2).
       01 STORED PIC X(4).
       01 BACK PIC X(2).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_CLOB';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_CLOB (T CLOB) END-EXEC.
           MOVE X"8790" TO TXT.
           EXEC SQL INSERT INTO CBL_SJIS_CLOB VALUES (:TXT) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(
               DBMS_LOB.SUBSTR(T, 10, 1)))
             INTO :STORED FROM CBL_SJIS_CLOB END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL SELECT T INTO :BACK FROM CBL_SJIS_CLOB END-EXEC.
           PERFORM SHOW-CODE.
           EVALUATE BACK
             WHEN X"8790" DISPLAY "FETCHED X'8790'"
             WHEN X"81E0" DISPLAY "FETCHED X'81E0'"
             WHEN OTHER DISPLAY "FETCHED OTHER BYTES"
           END-EVALUATE.
           EXEC SQL DROP TABLE CBL_SJIS_CLOB END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
