       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISCALLB.
      * X'8790' of JA16SJIS by CALL of a procedure into a database in
      * JA16SJIS: `run` and compiled programs keep the bytes (Database
      * Globalization Support Guide 19, GUID-372A5104). Java sends the
      * texts of CALL as characters, as a RAW in a function would not
      * take a value back from a parameter, and refuses this one, whose
      * character U+2252 the database stores as X'81E0'
      * (call-8790.java.out, T0350). The block after it is that of
      * block-two, which Java refuses alike.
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
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_CALB';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_CALB
             (K NUMBER(4), T VARCHAR2(10)) END-EXEC.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PROCEDURE CBL_SJIS_PCALB"
             "(T IN VARCHAR2) IS BEGIN"
             " INSERT INTO CBL_SJIS_CALB VALUES (1, T); END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE X"8790" TO TXT.
           EXEC SQL CALL CBL_SJIS_PCALB(:TXT) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_SJIS_CALB VALUES (2, :TXT);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(
               LISTAGG(T) WITHIN GROUP (ORDER BY K)))
             INTO :STORED FROM CBL_SJIS_CALB END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL DROP PROCEDURE CBL_SJIS_PCALB END-EXEC.
           EXEC SQL DROP TABLE CBL_SJIS_CALB END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
