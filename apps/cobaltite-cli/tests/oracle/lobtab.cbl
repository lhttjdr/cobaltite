       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBTAB.
      * Pro*COBOL with a database: host tables of locators of LOBs,
      * which ALLOCATE gives (G 10.2, 13-6), and which SELECT INTO and
      * FETCH fill, one LOB of a row for each element, and which INSERT
      * sends, one row for each element (7-5, 7-6, 7-10, 13-5). The same
      * with the answers of lobtab.toml.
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
          05 CLS SQL-CLOB OCCURS 3 TIMES.
       01 KEYS.
          05 KS PIC S9(4) COMP OCCURS 3 TIMES.
       01 TEXTS.
          05 TS PIC X(5) OCCURS 3 TIMES.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * Tables of the run before, if any: their errors are not shown.
           EXEC SQL DROP TABLE CBL_LT END-EXEC.
           EXEC SQL DROP TABLE CBL_LT2 END-EXEC.
           EXEC SQL CREATE TABLE CBL_LT (K NUMBER(4), C CLOB) END-EXEC.
           EXEC SQL CREATE TABLE CBL_LT2 (K NUMBER(4), C CLOB) END-EXEC.
           EXEC SQL INSERT INTO CBL_LT VALUES (1, 'A') END-EXEC.
           EXEC SQL INSERT INTO CBL_LT VALUES (2, 'BB') END-EXEC.
           EXEC SQL INSERT INTO CBL_LT VALUES (3, 'CCC') END-EXEC.
           EXEC SQL ALLOCATE :CLS END-EXEC.
      * SELECT INTO a table of locators: a LOB of a row in each. A
      * table is not subscripted in SQL (7-4), and a LOB statement has
      * one locator (13-7), so INSERT tells what the elements hold.
           MOVE 1 TO KS(1). MOVE 2 TO KS(2). MOVE 3 TO KS(3).
           EXEC SQL SELECT C INTO :CLS FROM CBL_LT ORDER BY K END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM SHOW-CLS.
      * FETCH into it, from the last row backwards.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT C FROM CBL_LT ORDER BY K DESC END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :CLS END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE C1 END-EXEC.
           PERFORM SHOW-CLS.
           EXEC SQL DROP TABLE CBL_LT2 END-EXEC.
           EXEC SQL DROP TABLE CBL_LT END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS" SQLERRD(3).
       SHOW-CLS.
      * INSERT with a table of keys and the table of locators.
           EXEC SQL DELETE FROM CBL_LT2 END-EXEC.
           EXEC SQL INSERT INTO CBL_LT2 VALUES (:KS, :CLS) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO TEXTS.
           EXEC SQL SELECT C INTO :TS FROM CBL_LT2 ORDER BY K
           END-EXEC.
           DISPLAY "CLS " TS(1) "|" TS(2) "|" TS(3) "|".
