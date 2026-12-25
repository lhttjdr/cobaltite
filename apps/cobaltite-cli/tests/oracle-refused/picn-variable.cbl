       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNV.
      * NLS_LANG JA16SJIS (.database file). The first FETCH of a
      * cursor variable defines the columns which it puts into PIC N
      * in the national character set (CHARSET_PICN=NCHAR_CHARSET,
      * Pro*COBOL Developer's Guide 26, 14.8.5); this one puts its
      * column into PIC X, so it stays in JA16SJIS, which lacks
      * characters of the AL32UTF8 database. A later FETCH of it into
      * PIC N is refused before it fetches, with run, compiled and in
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
       01 CUR SQL-CURSOR.
       01 TXT PIC N(4).
       01 OUT PIC X(8).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT 'AB' FROM DUAL
                 UNION ALL SELECT TO_CHAR(UNISTR('\00E9')) FROM DUAL;
             END;
           END-EXEC.
           EXEC SQL FETCH :CUR INTO :OUT END-EXEC.
           DISPLAY "FETCHED INTO PIC X".
           EXEC SQL FETCH :CUR INTO :TXT END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
