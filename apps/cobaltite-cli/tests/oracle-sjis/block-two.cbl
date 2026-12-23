       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISBLK2.
      * Two host variables with X'8790' and X'ED40' of JA16SJIS in a
      * block of PL/SQL, into a database in JA16SJIS: with NLS_LANG in
      * the character set of the database Oracle converts nothing
      * (Database Globalization Support Guide 19, GUID-372A5104), and
      * Pro*COBOL gives the block the bytes of the host variables
      * (Pro*COBOL Programmer's Guide 12.2, 4.9, 4-31).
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
       01 FIRST-TXT PIC X(2).
       01 SECOND-TXT PIC X(2).
       01 STORED PIC X(8).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_BLK2';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_BLK2 (T VARCHAR2(10))
           END-EXEC.
           MOVE X"8790" TO FIRST-TXT.
           MOVE X"ED40" TO SECOND-TXT.
           EXEC SQL EXECUTE
             BEGIN
               INSERT INTO CBL_SJIS_BLK2
                 VALUES (:FIRST-TXT || :SECOND-TXT);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(T))
             INTO :STORED FROM CBL_SJIS_BLK2 END-EXEC.
           DISPLAY "STORED " STORED.
           EXEC SQL DROP TABLE CBL_SJIS_BLK2 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
