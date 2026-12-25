       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNVC.
      * NLS_LANG JA16SJIS (.database file). A CLOB of a cursor
      * variable into PIC N: its first FETCH defines its columns into
      * PIC N in the national character set (CHARSET_PICN=
      * NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5), but a
      * CLOB is not defined as an NVARCHAR2, and comes in the set of
      * NLS_LANG, which lacks e-acute: refused as for a cursor
      * (picn-clob), with run, compiled and in Java.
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
       01 CUR SQL-CURSOR.
       01 TXT PIC N(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR
                 SELECT TO_CLOB(TO_CHAR(UNISTR('\00E9'))) FROM DUAL;
             END;
           END-EXEC.
           EXEC SQL FETCH :CUR INTO :TXT END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
