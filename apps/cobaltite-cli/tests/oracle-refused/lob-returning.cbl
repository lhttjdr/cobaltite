       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBRT.
      * Pro*COBOL with a database, refused: RETURNING ... INTO a locator
      * of a LOB (G 10.2, 13-5, 13-8), which is not done yet; SELECT
      * INTO and FETCH get them (tests/oracle/lob).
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
       01 A-CLOB SQL-CLOB.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :A-CLOB END-EXEC.
           EXEC SQL CREATE TABLE CBL_LT (C CLOB) END-EXEC.
           EXEC SQL INSERT INTO CBL_LT (C) VALUES (EMPTY_CLOB())
             RETURNING C INTO :A-CLOB END-EXEC.
           DISPLAY SQLCODE.
           STOP RUN.
