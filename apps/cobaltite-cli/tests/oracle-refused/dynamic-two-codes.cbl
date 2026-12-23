       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORADYN2.
      * NLS_LANG JA16SJIS (dynamic-two-codes.database), connected in
      * it, to the AL32UTF8 database: X'8790' of NEC row 13 in the
      * text of a dynamic statement, which Cobaltite parses and sends
      * as characters, where it is U+2252, whose code is X'81E0'
      * (Database Globalization Support Guide 19, GUID-372A5104):
      * refused until the text goes as its bytes (T0271 S3).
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
       01 STMT PIC X(40).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           STRING "BEGIN NULL; END; -- " X"8790" DELIMITED BY SIZE
             INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           DISPLAY "EXECUTED".
           STOP RUN.
