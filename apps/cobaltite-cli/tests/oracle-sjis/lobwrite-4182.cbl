       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLOBW.
      * LOB WRITE of X'4182' into a CLOB of a database in JA16SJIS,
      * with NLS_LANG in JA16SJIS. The AMOUNT counts characters
      * (Pro*COBOL Programmer's Guide 10.2, 13-17), and the buffer has
      * one, A, as Oracle drops a first byte at the end of a text
      * (measured: X'4182' is U+0041, oracle_sjis.rs, T0335; Database
      * Globalization Support Guide 19, GUID-372A5104). AMOUNT 1
      * writes A; AMOUNT 2 is more than the buffer has, an error which
      * the manual does not name (13-17), so it is refused. Java reads
      * the buffer alike, but refuses the WRITE: the JDBC driver takes
      * a CLOB only as characters, so X'4182' would not go as it is
      * (lobwrite-4182.java.out; T0454).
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
       01 VBUF PIC X(12) VARYING.
       01 AMT PIC S9(9) COMP.
       01 STORED PIC X(4).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_LWB';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_LWB (K NUMBER(4), C CLOB)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_LWB VALUES (1, EMPTY_CLOB())
           END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL SELECT C INTO :CL FROM CBL_SJIS_LWB WHERE K = 1
             FOR UPDATE END-EXEC.
           PERFORM SHOW-CODE.
           MOVE X"4182" TO VBUF-ARR.
           MOVE 2 TO VBUF-LEN.
           MOVE 1 TO AMT.
           EXEC SQL LOB WRITE :AMT FROM :VBUF INTO :CL END-EXEC.
           PERFORM SHOW-CODE.
           MOVE AMT TO SHOWN-N.
           DISPLAY "AMOUNT" SHOWN-N.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(
               DBMS_LOB.SUBSTR(C, 10, 1)))
             INTO :STORED FROM CBL_SJIS_LWB WHERE K = 1 END-EXEC.
           DISPLAY "STORED " STORED.
           MOVE 2 TO AMT.
           EXEC SQL LOB WRITE :AMT FROM :VBUF INTO :CL END-EXEC.
           DISPLAY "NOT REFUSED".
           EXEC SQL DROP TABLE CBL_SJIS_LWB END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
