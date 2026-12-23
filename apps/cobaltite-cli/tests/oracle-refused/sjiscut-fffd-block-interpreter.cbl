       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISFFBI.
      * sjiscut row 4, in a block, with plsql = "interpreter":
      * X'822041' from a host variable in JA16SJIS (NLS_LANG), a first
      * byte before a byte which cannot follow it, which Oracle
      * converts to U+FFFD A
      * at the database in AL32UTF8 (X'EFBFBD41', sjiscut.out;
      * Database Globalization Support Guide 19, GUID-372A5104, T0335),
      * but keeps as X'822041' at a database of the set of NLS_LANG.
      * The interpreter of PL/SQL takes characters and is connected to
      * its database in UTF-8, so U+FFFD, which no host variable has as
      * its own bytes, is refused (sql/interpreted.rs, T0249, T0342).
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
       01 K PIC S9(4).
       01 H3 PIC X(3).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJISFFBI';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJISFFBI
             (K NUMBER(4), T VARCHAR2(10))
           END-EXEC.
           MOVE 4 TO K. MOVE X"822041" TO H3.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_SJISFFBI VALUES (:K, :H3);
             END;
           END-EXEC.
           DISPLAY "INSERTED".
           EXEC SQL DROP TABLE CBL_SJISFFBI END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
