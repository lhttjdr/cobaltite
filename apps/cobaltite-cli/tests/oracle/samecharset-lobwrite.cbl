       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBWB.
      * NLS_LANG AL32UTF8, the character set of the database: LOB WRITE
      * sends the bytes of the buffer, in the character set of the
      * client (Pro*COBOL Programmer's Guide 12.2, 4-33; 10.2, 13-17),
      * here X'E38182FF', of which X'FF' is no character of it. Java
      * refuses it: the JDBC driver takes a CLOB only as characters
      * (Clob.setString), not as the bytes of the buffer (T0323).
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
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_LWB';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_LWB (K NUMBER(4), C CLOB)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_LWB VALUES (1, EMPTY_CLOB())
           END-EXEC.
      * Only the database knows this statement (lobvarchar.cbl).
           EXEC SQL DELETE FROM (SELECT K, C FROM CBL_LWB MODEL
             DIMENSION BY (K) MEASURES (C) RULES (C[2] = C[1]))
           END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL SELECT C INTO :CL FROM CBL_LWB WHERE K = 1
             FOR UPDATE END-EXEC.
           PERFORM SHOW-CODE.
           MOVE X'E38182FF' TO VBUF-ARR.
           MOVE 4 TO VBUF-LEN.
           MOVE 2 TO AMT.
           EXEC SQL LOB WRITE :AMT FROM :VBUF INTO :CL END-EXEC.
           PERFORM SHOW-CODE.
           MOVE AMT TO SHOWN-N.
           DISPLAY "AMOUNT" SHOWN-N.
           EXEC SQL DROP TABLE CBL_LWB END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
