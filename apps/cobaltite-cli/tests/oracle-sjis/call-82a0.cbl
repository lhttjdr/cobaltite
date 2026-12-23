       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISCALLA.
      * X'82A0' of JA16SJIS, a character which converts to itself, from
      * a host variable by CALL of a procedure and in a block of PL/SQL,
      * into a database in JA16SJIS: kept (Database Globalization
      * Support Guide 19, GUID-372A5104). The parameter is IN OUT and
      * set. Java refuses the CALL (call-82a0.java.out): the JDBC
      * driver gives back what the procedure leaves in it only as
      * characters, from which the server drops a first byte at the
      * end (GUID-B53EF51C), and no function can be put round a
      * parameter of CALL (T0353); the block alone is block-82a0.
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
       01 TXT PIC X(2).
       01 STORED PIC X(8).
       01 STMT PIC X(200).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_CALA';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_CALA
             (K NUMBER(4), T VARCHAR2(10)) END-EXEC.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PROCEDURE CBL_SJIS_PCALA"
             "(T IN OUT VARCHAR2) IS BEGIN"
             " INSERT INTO CBL_SJIS_CALA VALUES (1, T); T := T; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE X"82A0" TO TXT.
           EXEC SQL CALL CBL_SJIS_PCALA(:TXT) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_SJIS_CALA VALUES (2, :TXT);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(
               LISTAGG(T) WITHIN GROUP (ORDER BY K)))
             INTO :STORED FROM CBL_SJIS_CALA END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL DROP PROCEDURE CBL_SJIS_PCALA END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_CALA END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
