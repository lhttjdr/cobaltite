       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBSJ.
      * NLS_LANG JA16SJIS (lobreadsjis.database), with the database
      * and with the interpreter of PL/SQL (lobreadsjis.interpreter):
      * LOB READ gives the characters of a CLOB in the character set
      * of the client (G 10.2, 13-15; 12.2, 4-33), so that of U+3042 B is
      * X'82A042', AMOUNT 2 characters. There is no lobreadsjis.toml:
      * the DELETE of a subquery is only for the database to decide.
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
      * A table of the run before, if any: its error is not shown.
           EXEC SQL DROP TABLE CBL_LS END-EXEC.
           EXEC SQL CREATE TABLE CBL_LS (K NUMBER(4), C CLOB)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_LS
             VALUES (1, TO_CLOB(UNISTR('\3042') || 'B'))
           END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, C FROM CBL_LS MODEL
             DIMENSION BY (K) MEASURES (C) RULES (C[2] = C[1]))
           END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL SELECT C INTO :CL FROM CBL_LS WHERE K = 1
           END-EXEC.
           MOVE 10 TO AMT.
           EXEC SQL LOB READ :AMT FROM :CL INTO :VBUF END-EXEC.
           PERFORM SHOW-CODE.
           MOVE AMT TO SHOWN-N.
           DISPLAY "AMOUNT" SHOWN-N.
           MOVE VBUF-LEN TO SHOWN-N.
           DISPLAY "LENGTH" SHOWN-N.
           IF VBUF-ARR(1:3) = X'82A042'
               DISPLAY "READ X'82A042'"
           ELSE
               DISPLAY "READ OTHER BYTES"
           END-IF.
           EXEC SQL DROP TABLE CBL_LS END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
