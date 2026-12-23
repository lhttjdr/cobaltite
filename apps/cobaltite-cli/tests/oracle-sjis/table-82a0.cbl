       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISTABA.
      * X'82A0' of JA16SJIS, a character which converts to itself, and
      * X'8790' in two rows of a host table into a database in
      * JA16SJIS: both kept (Database Globalization Support Guide 19,
      * GUID-372A5104). Java sends the texts of both rows as RAWs in
      * UTL_RAW.CAST_TO_VARCHAR2, X'82A0' too (T0350).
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
       01 KEYS.
          05 KS PIC S9(4) COMP OCCURS 2 TIMES.
       01 TXTS.
          05 TXT PIC X(2) OCCURS 2 TIMES.
       01 STORED PIC X(8).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_TABA';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_TABA
             (K NUMBER(4), T VARCHAR2(10)) END-EXEC.
           MOVE 1 TO KS(1). MOVE 2 TO KS(2).
           MOVE X"82A0" TO TXT(1).
           MOVE X"8790" TO TXT(2).
           EXEC SQL INSERT INTO CBL_SJIS_TABA VALUES (:KS, :TXT)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(
               LISTAGG(T) WITHIN GROUP (ORDER BY K)))
             INTO :STORED FROM CBL_SJIS_TABA END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL DROP TABLE CBL_SJIS_TABA END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
