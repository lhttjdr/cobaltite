       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORANLS1.
      * Without NLS_LANG (no .database), whose default is
      * AMERICAN_AMERICA.US7ASCII (Database Globalization Support
      * Guide 19, 23, "Choosing a Locale with the NLS_LANG Environment
      * Variable"), CHAR data which is not ASCII is refused: which
      * bytes Pro*COBOL gives is not told (Programmer's Guide 12.2,
      * 4-33). The connection is in UTF-8 then.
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
       01 TXT PIC X(10).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT UNISTR('\3042') INTO :TXT FROM DUAL
           END-EXEC.
           DISPLAY "GOT " TXT.
           STOP RUN.
