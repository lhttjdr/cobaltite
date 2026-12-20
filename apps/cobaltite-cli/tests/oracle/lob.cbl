       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOB.
      * Pro*COBOL with a database: locators of LOBs which SELECT INTO
      * and FETCH get refer to the LOBs of the database, and the
      * statements of LOBs work on them there (G 10.2, 13-5 to 13-19):
      * DESCRIBE, READ, WRITE, WRITE APPEND, TRIM, ERASE, a temporary
      * LOB with APPEND and COPY, a BLOB, ASSIGN, OPEN and CLOSE. The
      * same with the answers of lob.toml, where the LOBs are those of
      * the answers.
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
       01 C2 SQL-CLOB.
       01 TL SQL-CLOB.
       01 BL SQL-BLOB.
       01 C3 SQL-CLOB.
       01 B3 SQL-BLOB.
       01 B2 SQL-BLOB.
       01 C4 SQL-CLOB.
       01 B4 SQL-BLOB.
       01 AMT PIC S9(9) COMP.
       01 OFF PIC S9(9) COMP.
       01 OFF2 PIC S9(9) COMP.
       01 N1 PIC S9(9) COMP.
       01 N2 PIC S9(9) COMP.
       01 BUF PIC X(10).
       01 BUF2 PIC X(20).
       01 BB PIC X(5).
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-M PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * A table of the run before, if any: its error is not shown.
           EXEC SQL DROP TABLE CBL_LB END-EXEC.
           EXEC SQL CREATE TABLE CBL_LB (K NUMBER(4), C CLOB, B BLOB)
           END-EXEC.
           EXEC SQL DROP TABLE CBL_LB2 END-EXEC.
           EXEC SQL CREATE TABLE CBL_LB2 (C CLOB, B BLOB) END-EXEC.
           EXEC SQL DROP TABLE CBL_LB3 END-EXEC.
           EXEC SQL CREATE TABLE CBL_LB3 (C CLOB, B BLOB) END-EXEC.
           EXEC SQL INSERT INTO CBL_LB
             VALUES (1, 'HELLO WORLD', HEXTORAW('414243')) END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL ALLOCATE :C2 END-EXEC.
           EXEC SQL ALLOCATE :TL END-EXEC.
           EXEC SQL ALLOCATE :BL END-EXEC.
           EXEC SQL SELECT C, B INTO :CL, :BL FROM CBL_LB WHERE K = 1
             FOR UPDATE END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL LOB DESCRIBE :CL GET LENGTH, ISTEMPORARY
             INTO :N1, :N2 END-EXEC.
           PERFORM SHOW-NS.
      * READ from an offset.
           MOVE 5 TO AMT. MOVE 7 TO OFF.
           EXEC SQL LOB READ :AMT FROM :CL AT :OFF INTO :BUF END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "READ " BUF "|" SHOWN-N.
      * WRITE at the start, then at the end.
           MOVE "ABC" TO BUF. MOVE 3 TO AMT. MOVE 1 TO OFF.
           EXEC SQL LOB WRITE :AMT FROM :BUF INTO :CL AT :OFF
           END-EXEC.
           MOVE "!!" TO BUF. MOVE 2 TO AMT.
           EXEC SQL LOB WRITE APPEND :AMT FROM :BUF INTO :CL END-EXEC.
           PERFORM SHOW-CL.
      * TRIM and ERASE, which fills with spaces.
           MOVE 9 TO AMT.
           EXEC SQL LOB TRIM :CL TO :AMT END-EXEC.
           MOVE 2 TO AMT. MOVE 2 TO OFF.
           EXEC SQL LOB ERASE :AMT FROM :CL AT :OFF END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "ERASED" SHOWN-N.
           PERFORM SHOW-CL.
      * A temporary LOB.
           EXEC SQL LOB CREATE TEMPORARY :TL END-EXEC.
           EXEC SQL LOB APPEND :CL TO :TL END-EXEC.
           MOVE 3 TO AMT. MOVE 7 TO OFF. MOVE 10 TO OFF2.
           EXEC SQL LOB COPY :AMT FROM :CL AT :OFF TO :TL AT :OFF2
           END-EXEC.
           EXEC SQL LOB DESCRIBE :TL GET LENGTH, ISTEMPORARY
             INTO :N1, :N2 END-EXEC.
           PERFORM SHOW-NS.
           MOVE 20 TO AMT. MOVE SPACES TO BUF2.
           EXEC SQL LOB READ :AMT FROM :TL INTO :BUF2 END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "TEMP " BUF2 "|" SHOWN-N.
           PERFORM SHOW-CODE.
           EXEC SQL LOB FREE TEMPORARY :TL END-EXEC.
      * A BLOB.
           MOVE 5 TO AMT. MOVE SPACES TO BB.
           EXEC SQL LOB READ :AMT FROM :BL INTO :BB END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "BLOB " BB "|" SHOWN-N.
      * A cursor which FETCH gets into locators (13-5).
           EXEC SQL ALLOCATE :C3 END-EXEC.
           EXEC SQL ALLOCATE :B3 END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT C, B FROM CBL_LB WHERE K = 1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :C3, :B3 END-EXEC.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE 9 TO AMT. MOVE SPACES TO BUF.
           EXEC SQL LOB READ :AMT FROM :C3 INTO :BUF END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "FETCH " BUF "|" SHOWN-N.
           MOVE 5 TO AMT. MOVE SPACES TO BB.
           EXEC SQL LOB READ :AMT FROM :B3 INTO :BB END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "FETCH " BB "|" SHOWN-N.
      * A locator which a statement sends: the table gets its LOB.
           EXEC SQL ALLOCATE :B2 END-EXEC.
           EXEC SQL INSERT INTO CBL_LB2 VALUES (:C3, :B3) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT C, B INTO :C2, :B2 FROM CBL_LB2 END-EXEC.
           MOVE 9 TO AMT. MOVE SPACES TO BUF.
           EXEC SQL LOB READ :AMT FROM :C2 INTO :BUF END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "SENT " BUF "|" SHOWN-N.
           MOVE 5 TO AMT. MOVE SPACES TO BB.
           EXEC SQL LOB READ :AMT FROM :B2 INTO :BB END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "SENT " BB "|" SHOWN-N.
      * ALLOCATE gives an empty LOB (13-5), which the table gets, and which is not NULL.
           EXEC SQL ALLOCATE :C4 END-EXEC.
           EXEC SQL ALLOCATE :B4 END-EXEC.
           EXEC SQL LOB DESCRIBE :C4 GET LENGTH, ISTEMPORARY
             INTO :N1, :N2 END-EXEC.
           PERFORM SHOW-NS.
           EXEC SQL INSERT INTO CBL_LB3 VALUES (:C4, :B4) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT C, B INTO :C2, :B2 FROM CBL_LB3 END-EXEC.
           EXEC SQL LOB DESCRIBE :C2 GET LENGTH INTO :N1 END-EXEC.
           EXEC SQL LOB DESCRIBE :B2 GET LENGTH INTO :N2 END-EXEC.
           PERFORM SHOW-NS.
           EXEC SQL SELECT CASE WHEN C IS NULL THEN 1 ELSE 0 END
             INTO :N1 FROM CBL_LB3 END-EXEC.
           EXEC SQL SELECT CASE WHEN B IS NULL THEN 1 ELSE 0 END
             INTO :N2 FROM CBL_LB3 END-EXEC.
           PERFORM SHOW-NS.
      * RETURNING ... INTO a locator gets the LOB of the row which it put in.
           EXEC SQL INSERT INTO CBL_LB3 (C) VALUES (EMPTY_CLOB())
             RETURNING C INTO :C4 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE "ABC" TO BUF. MOVE 3 TO AMT. MOVE 1 TO OFF.
           EXEC SQL LOB WRITE :AMT FROM :BUF INTO :C4 AT :OFF
           END-EXEC.
           MOVE 9 TO AMT. MOVE SPACES TO BUF.
           EXEC SQL LOB READ :AMT FROM :C4 INTO :BUF END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "RETURNED " BUF "|" SHOWN-N.
      * ASSIGN, OPEN and CLOSE.
           EXEC SQL LOB ASSIGN :CL TO :C2 END-EXEC.
           MOVE 4 TO AMT. MOVE SPACES TO BUF.
           EXEC SQL LOB READ :AMT FROM :C2 INTO :BUF END-EXEC.
           DISPLAY "ASSIGNED " BUF.
           EXEC SQL LOB OPEN :CL READ WRITE END-EXEC.
           EXEC SQL LOB DESCRIBE :CL GET ISOPEN INTO :N1 END-EXEC.
           EXEC SQL LOB CLOSE :CL END-EXEC.
           EXEC SQL LOB DESCRIBE :CL GET ISOPEN INTO :N2 END-EXEC.
           PERFORM SHOW-NS.
           EXEC SQL COMMIT END-EXEC.
           MOVE SPACES TO BUF2.
           EXEC SQL SELECT C INTO :BUF2 FROM CBL_LB WHERE K = 1
           END-EXEC.
           DISPLAY "TABLE " BUF2.
           EXEC SQL DROP TABLE CBL_LB3 END-EXEC.
           EXEC SQL DROP TABLE CBL_LB2 END-EXEC.
           EXEC SQL DROP TABLE CBL_LB END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
       SHOW-NS.
           MOVE N1 TO SHOWN-N. MOVE N2 TO SHOWN-M.
           DISPLAY "N" SHOWN-N SHOWN-M.
       SHOW-CL.
           MOVE 20 TO AMT. MOVE SPACES TO BUF2.
           EXEC SQL LOB READ :AMT FROM :CL INTO :BUF2 END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "CL " BUF2 "|" SHOWN-N.
