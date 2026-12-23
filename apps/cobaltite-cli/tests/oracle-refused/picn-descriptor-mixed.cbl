       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNX.
      * NLS_LANG JA16SJIS (.database file). One FETCH of C1 puts its
      * column into PIC N, so OPEN gets it in the national character
      * set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26,
      * 14.8.5); another FETCH into an ANSI descriptor would get those
      * characters converted by Cobaltite, not by Oracle: refused before
      * it fetches, with run, compiled and in Java.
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
       01 SDSC PIC X(6) VALUE "SELDSC".
       01 TXT PIC N(4).
       01 DYN-STATEMENT PIC X(80).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR :SDSC WITH MAX 20 END-EXEC.
           MOVE "SELECT 'AB' FROM DUAL UNION ALL SELECT 'CD' FROM DUAL"
             TO DYN-STATEMENT.
           EXEC SQL PREPARE S1 FROM :DYN-STATEMENT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL DESCRIBE OUTPUT S1 USING DESCRIPTOR :SDSC END-EXEC.
           EXEC SQL FETCH C1 INTO :TXT END-EXEC.
           DISPLAY "FETCHED INTO PIC N".
           EXEC SQL FETCH C1 INTO DESCRIPTOR :SDSC END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
