       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISPAD.
      * Host variables in JA16SJIS (NLS_LANG, sjispad.database) cut
      * inside a character and padded with blanks, sent to a database
      * in AL32UTF8, which converts them (Database Globalization
      * Support Guide 19, GUID-372A5104; Pro*COBOL Programmer's Guide
      * 12.2, 4.9, 4-31): what the database stores, in hexadecimal.
      * Pro*COBOL takes the blanks away from the bytes of PIC X before
      * it sends them (PICX=VARCHAR2, Programmer's Guide 10.2, 4-23,
      * 14-25), so that the first byte is at the end, where Oracle
      * drops it (sjiscut, T0335): X'82A08220' is X'E38182' (T0342).
      * A first byte before a blank inside the text is that of sjiscut
      * (T0335), which the interpreter of PL/SQL refuses.
      * The blocks send the same from PL/SQL; with the interpreter of
      * PL/SQL (sjispad.interpreter) and in Java, which take the
      * characters of the host variables, the same.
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
       01 H4 PIC X(4).
       01 H6 PIC X(6).
       01 STORED PIC X(16).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJISPAD';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJISPAD
             (K NUMBER(4), T VARCHAR2(10))
           END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, T FROM CBL_SJISPAD MODEL
             DIMENSION BY (K) MEASURES (T) RULES (T[2] = T[1]))
           END-EXEC.
           EXEC SQL SELECT VALUE INTO :DB-SET
             FROM NLS_DATABASE_PARAMETERS
             WHERE PARAMETER = 'NLS_CHARACTERSET' END-EXEC.
           DISPLAY "DATABASE " DB-SET.
           MOVE 1 TO K. MOVE X"82A082" TO H4.
           EXEC SQL INSERT INTO CBL_SJISPAD VALUES (:K, :H4) END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 2 TO K. MOVE X"4182" TO H4.
           EXEC SQL INSERT INTO CBL_SJISPAD VALUES (:K, :H4) END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 4 TO K. MOVE X"82A082" TO H4.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_SJISPAD VALUES (:K, :H4);
             END;
           END-EXEC.
           PERFORM SHOW-STORED.
           MOVE 5 TO K. MOVE X"4182" TO H6.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_SJISPAD VALUES (:K, :H6);
             END;
           END-EXEC.
           PERFORM SHOW-STORED.
           EXEC SQL DROP TABLE CBL_SJISPAD END-EXEC.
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
             INTO :STORED FROM CBL_SJISPAD WHERE K = :K END-EXEC.
           MOVE K TO SHOWN-N.
           DISPLAY "STORED" SHOWN-N " " STORED.
