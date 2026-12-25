       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBLOAD.
      * Pro*COBOL with a database: LOB LOAD FROM FILE of a BFILE into a
      * BLOB, and LOB FILE CLOSE ALL (G 10.2, 13-12, 13-14).
      * The BFILE is image.gif of the DIRECTORY CBL_LOB_DIR, which holds
      * HELLO and which tools/oracle-db.sh makes in the container. The
      * same with the answers of lobload.toml, whose bfiles has it.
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
       01 DIR PIC X(20) VALUE "CBL_LOB_DIR".
       01 FNAME PIC X(20) VALUE "image.gif".
       01 BF SQL-BFILE.
       01 CL SQL-CLOB.
       01 BL SQL-BLOB.
       01 AMT PIC S9(9) COMP.
       01 OFF PIC S9(9) COMP.
       01 OFF2 PIC S9(9) COMP.
       01 SHOWN-N PIC -(8)9.
       01 BUF PIC X(10).
       01 HEX PIC X(12).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DROP TABLE CBL_LL END-EXEC.
           EXEC SQL CREATE TABLE CBL_LL (K NUMBER(4), C CLOB, B BLOB)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_LL
             VALUES (1, EMPTY_CLOB(), EMPTY_BLOB()) END-EXEC.
           EXEC SQL ALLOCATE :BF END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL ALLOCATE :BL END-EXEC.
           EXEC SQL LOB FILE SET :BF DIRECTORY = :DIR, FILENAME = :FNAME
           END-EXEC.
           EXEC SQL SELECT C, B INTO :CL, :BL FROM CBL_LL WHERE K = 1
             FOR UPDATE END-EXEC.
      * LOAD FROM FILE into the BLOB: three bytes from the second, and
      * then the whole file after them.
           EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.
           MOVE 3 TO AMT. MOVE 2 TO OFF. MOVE 1 TO OFF2.
           EXEC SQL LOB LOAD :AMT FROM FILE :BF AT :OFF
             INTO :BL AT :OFF2
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 5 TO AMT. MOVE 1 TO OFF. MOVE 4 TO OFF2.
           EXEC SQL LOB LOAD :AMT FROM FILE :BF AT :OFF
             INTO :BL AT :OFF2
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL LOB FILE CLOSE ALL END-EXEC.
           PERFORM SHOW-CODE.
      * What the BLOB has.
           MOVE 10 TO AMT. MOVE SPACES TO BUF.
           EXEC SQL LOB READ :AMT FROM :BL INTO :BUF END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "BL " BUF "|" SHOWN-N.
      * LOAD FROM FILE into the CLOB: the five bytes of the file, which
      * the database reads as AL16UTF16 (measured, docs/using/input/).
           EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.
           MOVE 5 TO AMT. MOVE 1 TO OFF. MOVE 1 TO OFF2.
           EXEC SQL LOB LOAD :AMT FROM FILE :BF AT :OFF
             INTO :CL AT :OFF2
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL LOB FILE CLOSE ALL END-EXEC.
      * The two characters U+4845 U+4C4C: READ gives 2, and they are
      * the six bytes E4 A1 85 E4 B1 8C.
           MOVE 10 TO AMT. MOVE SPACES TO BUF.
           EXEC SQL LOB READ :AMT FROM :CL INTO :BUF END-EXEC.
           MOVE AMT TO SHOWN-N.
           DISPLAY "CL LEN" SHOWN-N.
           MOVE SPACES TO HEX.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(
             DBMS_LOB.SUBSTR(C, 100, 1))) INTO :HEX FROM CBL_LL
             WHERE K = 1 END-EXEC.
           DISPLAY "CL " HEX.
           EXEC SQL DROP TABLE CBL_LL END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
