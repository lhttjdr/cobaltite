       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOSTBEHIND.
      * Pro*COBOL with a database: a host variable which redefines a
      * shorter record. Its end, which nothing has set, goes into the
      * table: the blanks of a PIC X are sent (CHARF, the default).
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
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 PRODUCT PIC X(4) VALUE "AB12".
       01 LONGER REDEFINES PRODUCT PIC X(6).
       01 HEX PIC X(12).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_BEHIND'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_BEHIND (V VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_BEHIND VALUES (:LONGER) END-EXEC.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(V)) INTO :HEX
             FROM CBL_BEHIND END-EXEC.
           DISPLAY HEX.
           EXEC SQL DROP TABLE CBL_BEHIND END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
