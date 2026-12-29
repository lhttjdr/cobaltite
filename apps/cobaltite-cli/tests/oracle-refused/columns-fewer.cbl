       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLSFEWER.
      * Pro*COBOL with a database: more host variables than columns
      * are the point USQ116 (Programmer's Guide 10.2, 8-9 against
      * 9-17). PHV-096.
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
       01 A PIC S9(4) COMP.
       01 B PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT 1 INTO :A, :B FROM DUAL END-EXEC.
           DISPLAY "SQLCODE " SQLCODE " [" SQLWARN "]".
           STOP RUN.
