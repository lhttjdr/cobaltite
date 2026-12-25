       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWSH.
      * A RAW of two bytes for a host variable of EXEC SQL VAR ... IS
      * RAW(4): no page tells what the rest of it gets (Pro*COBOL
      * Programmer's Guide 10.2, 4-6, Table 4-9 on 4-31, 4-18, 4-19),
      * the point USQ070, refused with run, compiled and in Java,
      * before the host variable gets anything (T0518).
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
       01 RW PIC X(4) VALUE "WXYZ".
           EXEC SQL VAR RW IS RAW(4) END-EXEC.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT HEXTORAW('4142') INTO :RW FROM DUAL
           END-EXEC.
           DISPLAY "NOT REFUSED [" RW "]".
           STOP RUN.
