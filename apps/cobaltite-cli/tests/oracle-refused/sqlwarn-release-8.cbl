       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLWREL8.
      * Pro*COBOL with a database: the flags of SQLWARN after a warning
      * of the database with the release 8.0 are the point USQ115
      * (Programmer's Guide 8.0.5, 9-20 against 9-25). PHV-177.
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
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL CREATE OR REPLACE PROCEDURE CBL_REL8P AS
               BEGIN NOSUCH; END; END-EXEC.
           DISPLAY "SQLCODE " SQLCODE " [" SQLWARN "]".
           STOP RUN.
