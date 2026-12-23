       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLOGON2.
      * Two connections at a database in JA16SJIS, the second AT DB2.
      * `run` and compiled programs connect both through OCI. Java may
      * not: without orai18n.jar the Oracle JDBC driver fails a second
      * logon in the same JVM at a database in JA16SJIS ("ORA-17056:
      * Non supported character set", measured with ojdbc11 23.26.4,
      * T0337), and Java refuses it there with why
      * (second-logon.without-orai18n.out); with orai18n.jar it
      * connects.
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
       01 N PIC S9(9) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DECLARE DB2 DATABASE END-EXEC.
           EXEC SQL AT DB2 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL AT DB2 SELECT 2 INTO :N FROM DUAL END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "AT DB2" SHOWN-N.
           EXEC SQL AT DB2 COMMIT WORK RELEASE END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
