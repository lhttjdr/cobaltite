       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNL.
      * A LONG RAW column into PIC N: Oracle gives it as hexadecimal
      * CHAR data, which Pro*COBOL gets in the national character set
      * (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26,
      * 14.8.5), but a LONG cannot be defined as NVARCHAR2: refused with
      * the same text as for LONG and CLOB, with run, compiled and in
      * Java.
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
       01 TXT PIC N(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_PICNL';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_PICNL (V LONG RAW) END-EXEC.
           EXEC SQL INSERT INTO CBL_PICNL VALUES (HEXTORAW('41'))
           END-EXEC.
           EXEC SQL SELECT V INTO :TXT FROM CBL_PICNL END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
