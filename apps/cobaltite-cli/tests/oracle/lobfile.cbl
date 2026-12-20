       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBFILE.
      * Pro*COBOL with a database: a BFILE locator, which LOB FILE SET
      * initializes (G 10.2, 13-6, 13-12, 13-13), which a statement
      * sends, which a query gets, and which RETURNING ... INTO gives.
      * The same with the answers of lobfile.toml.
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
       01 DIR PIC X(10) VALUE "LOB_DIR".
       01 FNAME PIC X(10) VALUE "image.gif".
       01 BF SQL-BFILE.
       01 BF2 SQL-BFILE.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DROP TABLE CBL_BF END-EXEC.
           EXEC SQL CREATE TABLE CBL_BF (K NUMBER(4), B BFILE)
           END-EXEC.
           EXEC SQL ALLOCATE :BF END-EXEC.
           EXEC SQL ALLOCATE :BF2 END-EXEC.
           EXEC SQL LOB FILE SET :BF DIRECTORY = :DIR, FILENAME = :FNAME
           END-EXEC.
           PERFORM SHOW-CODE.
      * The DIRECTORY and FILENAME of the BFILE.
           MOVE SPACES TO DIR FNAME.
           EXEC SQL LOB DESCRIBE :BF GET DIRECTORY, FILENAME
             INTO :DIR, :FNAME END-EXEC.
           DISPLAY "FILE " DIR "|" FNAME "|".
      * A statement sends the BFILE locator, and a query gets it back.
           EXEC SQL INSERT INTO CBL_BF VALUES (1, :BF) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT B INTO :BF2 FROM CBL_BF WHERE K = 1
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO DIR FNAME.
           EXEC SQL LOB DESCRIBE :BF2 GET DIRECTORY, FILENAME
             INTO :DIR, :FNAME END-EXEC.
           DISPLAY "GOT " DIR "|" FNAME "|".
      * RETURNING ... INTO a BFILE locator.
           EXEC SQL INSERT INTO CBL_BF VALUES (2, BFILENAME('LOB_DIR',
             'image.gif')) RETURNING B INTO :BF2 END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO DIR FNAME.
           EXEC SQL LOB DESCRIBE :BF2 GET DIRECTORY, FILENAME
             INTO :DIR, :FNAME END-EXEC.
           DISPLAY "RETURNED " DIR "|" FNAME "|".
           EXEC SQL DROP TABLE CBL_BF END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
