       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISCUT.
      * Host variables in JA16SJIS (NLS_LANG, sjiscut.database) which
      * end inside a character, sent to a database in AL32UTF8, which
      * converts them (Database Globalization Support Guide 19,
      * GUID-372A5104; Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31):
      * what the database stores, in hexadecimal (T0335).
      * - A first byte at the end, X'4182' and X'82A082', is dropped;
      *   X'82' alone becomes NULL.
      * - X'8220' keeps its blank, as PICX=CHARF, the default, sends
      *   it (Programmer's Guide 10.2, 4-23, 14-25; T0352), so that
      *   both are one U+FFFD; sjispad has PICX=VARCHAR2. X'41822020'
      *   is A, U+FFFD and the last blank (T0453).
      * - A first byte before a byte which cannot follow it, X'822041',
      *   and a code of no character, X'8241', are U+FFFD.
      * The blocks send the same from PL/SQL. Not with the interpreter
      * of PL/SQL: Cobaltite refuses a first byte alone, and one
      * before the blanks which CHARF sends (T0342, T0352, T0453;
      * sql/nls.rs), and X'822041', which it reads as U+FFFD
      * (oracle-refused sjiscut-fffd-interpreter,
      * sjiscut-fffd-block-interpreter).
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
       01 SHOWN-N PIC -(8)9.
       01 DB-SET PIC X(8).
       01 K PIC S9(4).
       01 H1 PIC X(1).
       01 H2 PIC X(2).
       01 H3 PIC X(3).
       01 H4 PIC X(4).
       01 STORED PIC X(12).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJISCUT';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJISCUT
             (K NUMBER(4), T VARCHAR2(10))
           END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, T FROM CBL_SJISCUT MODEL
             DIMENSION BY (K) MEASURES (T) RULES (T[2] = T[1]))
           END-EXEC.
           EXEC SQL SELECT VALUE INTO :DB-SET
             FROM NLS_DATABASE_PARAMETERS
             WHERE PARAMETER = 'NLS_CHARACTERSET' END-EXEC.
           DISPLAY "DATABASE " DB-SET.
           MOVE 1 TO K. MOVE X"4182" TO H2.
           EXEC SQL INSERT INTO CBL_SJISCUT VALUES (:K, :H2) END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 2 TO K. MOVE X"82" TO H1.
           EXEC SQL INSERT INTO CBL_SJISCUT VALUES (:K, :H1) END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 3 TO K. MOVE X"8220" TO H2.
           EXEC SQL INSERT INTO CBL_SJISCUT VALUES (:K, :H2) END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 4 TO K. MOVE X"822041" TO H3.
           EXEC SQL INSERT INTO CBL_SJISCUT VALUES (:K, :H3) END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 5 TO K. MOVE X"418241" TO H3.
           EXEC SQL INSERT INTO CBL_SJISCUT VALUES (:K, :H3) END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 6 TO K. MOVE X"82A082" TO H3.
           EXEC SQL INSERT INTO CBL_SJISCUT VALUES (:K, :H3) END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 7 TO K. MOVE X"4182" TO H2.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_SJISCUT VALUES (:K, :H2);
             END;
           END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 8 TO K. MOVE X"82A082" TO H3.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_SJISCUT VALUES (:K, :H3);
             END;
           END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 9 TO K. MOVE X"41822020" TO H4.
           EXEC SQL INSERT INTO CBL_SJISCUT VALUES (:K, :H4) END-EXEC.
           PERFORM SHOW-STORED.
           EXEC SQL DROP TABLE CBL_SJISCUT END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-STORED.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STORED.
           EXEC SQL SELECT NVL(RAWTOHEX(UTL_RAW.CAST_TO_RAW(T)), 'NULL')
             INTO :STORED FROM CBL_SJISCUT WHERE K = :K END-EXEC.
           MOVE K TO SHOWN-N.
           DISPLAY "STORED" SHOWN-N " " STORED.
