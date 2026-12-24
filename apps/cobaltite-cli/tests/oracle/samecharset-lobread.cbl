       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBRD.
      * NLS_LANG AL32UTF8 (samecharset-lobread.database), the character
      * set of the database (GUID-372A5104). A CLOB has the character
      * U+FFFD, which TO_CLOB made of X'FF', no character of AL32UTF8.
      * ODPI-C gives the bytes of the CLOB in the set of NLS_LANG; the
      * JDBC driver reads a CLOB only as characters (LOB READ, 13-15),
      * so that Java does not know the bytes and refuses it
      * (docs/evidence/sql.md#jdbc-bytes).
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
       01 TXT PIC X(6).
       01 CL SQL-CLOB.
       01 AMT PIC S9(9) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SCL';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SCL (K NUMBER(4), C CLOB)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SCL VALUES (1,
             TO_CLOB(UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF'))))
             END-EXEC.
           PERFORM SHOW-CODE.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K FROM CBL_SCL MODEL
             DIMENSION BY (K) MEASURES (0 M) RULES (M[2] = 1))
           END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL SELECT C INTO :CL FROM CBL_SCL END-EXEC.
           MOVE 2 TO AMT.
           EXEC SQL LOB READ :AMT FROM :CL INTO :TXT END-EXEC.
           PERFORM SHOW-CODE.
           IF TXT(1:3) = X'E38182'
             DISPLAY "LOB READ SAME"
           ELSE
             DISPLAY "LOB READ OTHER"
           END-IF.
           EXEC SQL DROP TABLE CBL_SCL END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
