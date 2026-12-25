       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISR8220.
      * X'8220', a first byte of JA16SJIS before a blank, as a text cut
      * inside a character and padded has it, at a database in JA16SJIS:
      * the conversion of the server to UTF-8 makes both bytes one U+FFFD
      * (Database Globalization Support Guide 19, Table 7-6,
      * GUID-B53EF51C). From the host variable the blank goes too, as
      * PICX=CHARF, the default, keeps trailing blanks (Pro*COBOL
      * Programmer's Guide 10.2, 4-23, 14-25; T0352).
      * Row 1 gets the bytes from SQL (UTL_RAW), row 2 from a host
      * variable; each is fetched into a host variable, shown in
      * hexadecimal. With NLS_LANG in the character set of the database
      * Oracle converts nothing (Database Globalization Support Guide
      * 19, GUID-372A5104; Pro*COBOL Programmer's Guide 12.2, 4.9,
      * 4-31).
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
       01 TXT PIC X(2).
       01 STORED PIC X(8).
       01 BACK PIC X(4).
       01 BACK-HEX PIC X(8).
       01 HEX-DIGITS PIC X(16) VALUE "0123456789ABCDEF".
       01 PAIR.
          05 FILLER PIC X VALUE LOW-VALUE.
          05 PAIR-B PIC X.
       01 PAIR-N REDEFINES PAIR PIC 9(4) COMP.
       01 I PIC 9(4) COMP.
       01 H PIC 9(4) COMP.
       01 L PIC 9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT VALUE INTO :DB-SET
             FROM NLS_DATABASE_PARAMETERS
             WHERE PARAMETER = 'NLS_CHARACTERSET' END-EXEC.
           DISPLAY "DATABASE " DB-SET.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_SJIS_R8220';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_SJIS_R8220
             (K NUMBER, T VARCHAR2(10))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_SJIS_R8220 VALUES
             (1, UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('8220'))) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(T))
             INTO :STORED FROM CBL_SJIS_R8220 WHERE K = 1 END-EXEC.
           DISPLAY "STORED 1 " STORED.
           MOVE SPACES TO BACK.
           EXEC SQL SELECT T INTO :BACK FROM CBL_SJIS_R8220 WHERE K = 1
           END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM SHOW-BACK.
           MOVE X"8220" TO TXT.
           EXEC SQL INSERT INTO CBL_SJIS_R8220 VALUES (2, :TXT) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT RAWTOHEX(UTL_RAW.CAST_TO_RAW(T))
             INTO :STORED FROM CBL_SJIS_R8220 WHERE K = 2 END-EXEC.
           DISPLAY "STORED 2 " STORED.
           MOVE SPACES TO BACK.
           EXEC SQL SELECT T INTO :BACK FROM CBL_SJIS_R8220 WHERE K = 2
           END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM SHOW-BACK.
           EXEC SQL DROP TABLE CBL_SJIS_R8220 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-BACK.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             MOVE BACK(I:1) TO PAIR-B
             DIVIDE PAIR-N BY 16 GIVING H REMAINDER L
             MOVE HEX-DIGITS(H + 1:1) TO BACK-HEX(I * 2 - 1:1)
             MOVE HEX-DIGITS(L + 1:1) TO BACK-HEX(I * 2:1)
           END-PERFORM.
           DISPLAY "FETCHED " BACK-HEX.
