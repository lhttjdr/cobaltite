       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBTB.
      * Pro*COBOL with a database, refused: a host table of locators of
      * LOBs (G 10.2, 13-5, 13-8), which is not done yet; SELECT INTO,
      * FETCH and RETURNING get single locators (tests/oracle/lob).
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
       01 LOCS.
          05 A-CLOBS SQL-CLOB OCCURS 2 TIMES.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :A-CLOBS END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT TO_CLOB('A') FROM DUAL END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :A-CLOBS END-EXEC.
           DISPLAY SQLCODE.
           STOP RUN.
