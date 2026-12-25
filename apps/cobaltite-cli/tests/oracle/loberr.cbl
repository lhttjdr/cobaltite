       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBERR.
      * Pro*COBOL with a database: what the database says is an error
      * of the LOB statements is the SQLCODE (G 10.2, 13-5 to 13-19),
      * which the answers refuse; writing after the end fills the gap
      * with spaces in a CLOB and zero bytes in a BLOB (13-10, 13-12);
      * and what the database does with a locator of SELECT without
      * FOR UPDATE and with a temporary LOB in INSERT. There is no
      * loberr.toml: the DELETE of a subquery is only for the database
      * to decide, so without it refused.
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
       01 CL SQL-CLOB.
       01 BL SQL-BLOB.
       01 C2 SQL-CLOB.
       01 TL SQL-CLOB.
       01 AMT PIC S9(9) COMP.
       01 OFF PIC S9(9) COMP.
       01 N1 PIC S9(9) COMP.
       01 SHOWN-N PIC -(8)9.
       01 BUF PIC X(10).
       01 BUF2 PIC X(20).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * A table of the run before, if any: its error is not shown.
           EXEC SQL DROP TABLE CBL_LE END-EXEC.
           EXEC SQL CREATE TABLE CBL_LE (K NUMBER(4), C CLOB, B BLOB)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_LE
             VALUES (1, 'HELLO', HEXTORAW('414243')) END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, C, B FROM CBL_LE MODEL
             DIMENSION BY (K) MEASURES (C, B) RULES (C[1] = C[1]))
           END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL ALLOCATE :BL END-EXEC.
           EXEC SQL ALLOCATE :C2 END-EXEC.
           EXEC SQL ALLOCATE :TL END-EXEC.
           EXEC SQL SELECT C, B INTO :CL, :BL FROM CBL_LE WHERE K = 1
             FOR UPDATE END-EXEC.
      * TRIM to more than the length: ORA-22926.
           MOVE 9 TO AMT.
           EXEC SQL LOB TRIM :CL TO :AMT END-EXEC.
           PERFORM SHOW-CODE.
      * A second OPEN: ORA-22293.
           EXEC SQL LOB OPEN :CL READ ONLY END-EXEC.
           EXEC SQL LOB OPEN :CL READ ONLY END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL LOB CLOSE :CL END-EXEC.
      * CLOSE of a LOB which is not open: ORA-22289.
           EXEC SQL LOB CLOSE :CL END-EXEC.
           PERFORM SHOW-CODE.
      * READ after the end: NOT FOUND, ORA-01403.
           MOVE 3 TO AMT. MOVE 6 TO OFF.
           EXEC SQL LOB READ :AMT FROM :CL AT :OFF INTO :BUF END-EXEC.
           PERFORM SHOW-CODE.
      * WRITE after the end: the gap is spaces in a CLOB.
           MOVE "Z" TO BUF. MOVE 1 TO AMT. MOVE 8 TO OFF.
           EXEC SQL LOB WRITE :AMT FROM :BUF INTO :CL AT :OFF
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 20 TO AMT. MOVE SPACES TO BUF2.
           EXEC SQL LOB READ :AMT FROM :CL INTO :BUF2 END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "CL " BUF2 "|" SHOWN-N.
      * And zero bytes in a BLOB.
           MOVE "Z" TO BUF. MOVE 1 TO AMT. MOVE 6 TO OFF.
           EXEC SQL LOB WRITE :AMT FROM :BUF INTO :BL AT :OFF
           END-EXEC.
           EXEC SQL LOB DESCRIBE :BL GET LENGTH INTO :N1 END-EXEC.
           MOVE N1 TO SHOWN-N.
           DISPLAY "BLOB LENGTH" SHOWN-N.
      * The chunk size of a CLOB of a table.
           EXEC SQL LOB DESCRIBE :CL GET CHUNKSIZE INTO :N1 END-EXEC.
           MOVE N1 TO SHOWN-N.
           DISPLAY "CHUNK" SHOWN-N.
      * A locator which SELECT got without FOR UPDATE can be written:
      * the SELECT ... FOR UPDATE above locked its row (T0508, T0524).
           EXEC SQL SELECT C INTO :C2 FROM CBL_LE WHERE K = 1 END-EXEC.
           MOVE "Z" TO BUF. MOVE 1 TO AMT. MOVE 1 TO OFF.
           EXEC SQL LOB WRITE :AMT FROM :BUF INTO :C2 AT :OFF
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 5 TO AMT. MOVE SPACES TO BUF.
           EXEC SQL LOB READ :AMT FROM :C2 INTO :BUF END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "SEL " BUF "|" SHOWN-N.
      * A temporary LOB in INSERT ... VALUES inserts its value.
           EXEC SQL LOB CREATE TEMPORARY :TL END-EXEC.
           MOVE "TEMP" TO BUF. MOVE 4 TO AMT. MOVE 1 TO OFF.
           EXEC SQL LOB WRITE :AMT FROM :BUF INTO :TL AT :OFF
           END-EXEC.
           EXEC SQL INSERT INTO CBL_LE (K, C) VALUES (2, :TL)
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO BUF2.
           EXEC SQL SELECT C INTO :BUF2 FROM CBL_LE WHERE K = 2
           END-EXEC.
           DISPLAY "TEMP " BUF2 "|".
           EXEC SQL DROP TABLE CBL_LE END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
