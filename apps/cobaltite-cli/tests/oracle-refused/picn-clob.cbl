       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNC.
      * NLS_LANG JA16SJIS (.database file). A CLOB into PIC N, which
      * Pro*COBOL gets in the national character set (CHARSET_PICN=
      * NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5), is not
      * defined as an NVARCHAR2 as a VARCHAR2 is, and comes in the set
      * of NLS_LANG, which lacks e-acute: refused with run, compiled
      * and in Java.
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
           EXEC SQL SELECT TO_CLOB(TO_CHAR(UNISTR('\00E9')))
               INTO :TXT FROM DUAL
           END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
