       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISPICN.
      * X'8790' put into a database in JA16SJIS as bytes, and fetched
      * into PIC N, which Pro*COBOL gets in the national character set
      * (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's Guide 26,
      * 14.8.5): Oracle converts it to U+2252, as X'81E0', so the
      * character is known, where the bytes of NLS_LANG would be read
      * as either code (GUID-372A5104). NLS_NCHAR is AL16UTF16.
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
       01 NTXT PIC N(2).
       01 NTXT-HEX REDEFINES NTXT PIC X(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_PICN';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_PICN (T VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_PICN VALUES
             (UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('87908148'))) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT T INTO :NTXT FROM CBL_SJIS_PICN END-EXEC.
           PERFORM SHOW-CODE.
           EVALUATE NTXT-HEX
             WHEN X"2252FF1F" DISPLAY "FETCHED U+2252 U+FF1F"
             WHEN OTHER DISPLAY "FETCHED OTHER CHARACTERS"
           END-EVALUATE.
           EXEC SQL DROP TABLE CBL_SJIS_PICN END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
