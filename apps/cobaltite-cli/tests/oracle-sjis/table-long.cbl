       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISTABL2.
      * Two rows of a host table into a database in JA16SJIS: X'8790'
      * and 1001 times X'82A0', each 2002 bytes with the blanks that
      * PICX=CHARF keeps (Programmer's Guide 10.2, 14-25). `run` and
      * compiled programs keep both (Database Globalization Support
      * Guide 19, GUID-372A5104). Java would send the bytes as RAWs in
      * UTL_RAW.CAST_TO_VARCHAR2 for X'8790', but a RAW has at most
      * 2000 bytes, so it refuses the first (table-long.java.out, T0350,
      * T0352).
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
          05 TXT PIC X(2002) OCCURS 2 TIMES.
       01 STORED PIC X(4).
       01 N PIC S9(9) COMP.
       01 J PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_TLNG';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_TLNG
             (K NUMBER(4), T VARCHAR2(4000)) END-EXEC.
           MOVE 1 TO KS(1). MOVE 2 TO KS(2).
           MOVE SPACES TO TXTS.
           MOVE X"8790" TO TXT(1)(1:2).
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 1001
             MOVE X"82A0" TO TXT(2)(2 * J - 1:2)
           END-PERFORM.
           EXEC SQL INSERT INTO CBL_SJIS_TLNG VALUES (:KS, :TXT)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT SUM(LENGTHB(T)) INTO :N FROM CBL_SJIS_TLNG
           END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "BYTES" SHOWN-N.
           EXEC SQL SELECT
             RAWTOHEX(UTL_RAW.CAST_TO_RAW(SUBSTRB(T, 1, 2)))
             INTO :STORED FROM CBL_SJIS_TLNG WHERE K = 1 END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL DROP TABLE CBL_SJIS_TLNG END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
