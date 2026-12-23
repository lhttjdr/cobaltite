       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORABYTEN.
      * NLS_LANG AL32UTF8, the character set of the database, which
      * keeps X'E38182FF' of UTL_RAW as it is (GUID-372A5104), NLS_NCHAR
      * AL16UTF16. A PIC N host variable gets it in the national
      * character set (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's
      * Guide 26, 14.8.5): as Oracle converts it, with run, compiled
      * and in Java.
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
       01 NTXT PIC N(4).
       01 NTXT-HEX REDEFINES NTXT PIC X(8).
       01 HEXS PIC X(16).
       01 I PIC 99.
       01 B PIC 999.
       01 H PIC 99.
       01 L PIC 99.
       01 D PIC X(16) VALUE "0123456789ABCDEF".
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_BYTESN';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_BYTESN (V VARCHAR2(6)) END-EXEC.
           EXEC SQL INSERT INTO CBL_BYTESN VALUES (
             UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('E38182FF')))
             END-EXEC.
           EXEC SQL SELECT V INTO :NTXT FROM CBL_BYTESN END-EXEC.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
               COMPUTE B = FUNCTION ORD(NTXT-HEX(I:1)) - 1
               COMPUTE H = B / 16
               COMPUTE L = B - H * 16
               MOVE D(H + 1:1) TO HEXS(I * 2 - 1:1)
               MOVE D(L + 1:1) TO HEXS(I * 2:1)
           END-PERFORM.
           DISPLAY HEXS.
           STOP RUN.
