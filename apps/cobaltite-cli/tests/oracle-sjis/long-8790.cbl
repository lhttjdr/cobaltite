       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISLONG.
      * X'8790' and 1000 times X'82A0', 2002 bytes, from a host variable
      * into a database in JA16SJIS: `run` and compiled programs keep
      * the bytes (Database Globalization Support Guide 19,
      * GUID-372A5104). Java sends the bytes of a host variable as a RAW
      * in UTL_RAW.CAST_TO_VARCHAR2, which has at most 2000 bytes, and
      * as characters these would change: it refuses the text
      * (long-8790.java.out, T0350).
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
       01 TXT PIC X(2002).
       01 STORED PIC X(4).
       01 N PIC S9(9) COMP.
       01 J PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_LONG';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_LONG (T VARCHAR2(4000))
           END-EXEC.
           MOVE X"8790" TO TXT(1:2).
           PERFORM VARYING J FROM 2 BY 1 UNTIL J > 1001
             MOVE X"82A0" TO TXT(2 * J - 1:2)
           END-PERFORM.
           EXEC SQL INSERT INTO CBL_SJIS_LONG VALUES (:TXT) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT LENGTHB(T) INTO :N FROM CBL_SJIS_LONG
           END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "BYTES" SHOWN-N.
           EXEC SQL SELECT
             RAWTOHEX(UTL_RAW.CAST_TO_RAW(SUBSTRB(T, 1, 2)))
             INTO :STORED FROM CBL_SJIS_LONG END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL DROP TABLE CBL_SJIS_LONG END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
