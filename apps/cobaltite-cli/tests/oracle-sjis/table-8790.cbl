       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISTABL.
      * X'8790' and X'ED40' of JA16SJIS from a host table into a
      * database in JA16SJIS, and back into a host table: with NLS_LANG
      * in the character set of the database Oracle converts nothing
      * (Database Globalization Support Guide 19, GUID-372A5104;
      * Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31).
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
       01 BACKS.
          05 BACK PIC X(2) OCCURS 2 TIMES.
       01 I PIC 9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_TABL';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_TABL
             (K NUMBER(4), T VARCHAR2(10)) END-EXEC.
           MOVE 1 TO KS(1). MOVE 2 TO KS(2).
           MOVE X"8790" TO TXT(1).
           MOVE X"ED40" TO TXT(2).
           EXEC SQL INSERT INTO CBL_SJIS_TABL VALUES (:KS, :TXT)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(
               LISTAGG(T) WITHIN GROUP (ORDER BY K)))
             INTO :STORED FROM CBL_SJIS_TABL END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL SELECT T INTO :BACK FROM CBL_SJIS_TABL ORDER BY K
           END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2
             EVALUATE BACK(I)
               WHEN X"8790" DISPLAY "FETCHED X'8790'"
               WHEN X"81E0" DISPLAY "FETCHED X'81E0'"
               WHEN X"ED40" DISPLAY "FETCHED X'ED40'"
               WHEN X"FA5C" DISPLAY "FETCHED X'FA5C'"
               WHEN OTHER DISPLAY "FETCHED OTHER BYTES"
             END-EVALUATE
           END-PERFORM.
           EXEC SQL DROP TABLE CBL_SJIS_TABL END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
