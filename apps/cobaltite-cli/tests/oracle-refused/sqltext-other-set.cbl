       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORATXTEU.
      * Shift_JIS (sqltext-other-set.args), with X'82A0' (U+3042) in
      * the text of a statement, and NLS_LANG JA16EUC. Pro*COBOL sends
      * the bytes of the source, which Oracle takes as JA16EUC
      * (Database Globalization Support Guide 19, GUID-50BE1BB8), and
      * no page tells what becomes of them then
      * (docs/evidence/sql.md#procobol-sql-text-not-nls), so it
      * is refused, also in Java (T0301).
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
       01 TXT PIC X(8).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT ASCIISTR('‚ ') INTO :TXT FROM DUAL
           END-EXEC.
           DISPLAY "CONVERTED " TXT.
           STOP RUN.
