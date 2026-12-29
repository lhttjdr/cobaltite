       IDENTIFICATION DIVISION.
       PROGRAM-ID. FETCHAFTER.
      * Pro*COBOL with a database: the FETCH after one which ended at
      * a number too large is the point USQ117 (Programmer's Guide
      * 10.2, 7-6). PHV-174.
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
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT 70000 FROM DUAL CONNECT BY LEVEL < 4 END-EXEC.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :A END-EXEC.
           EXEC SQL FETCH C1 INTO :A END-EXEC.
           DISPLAY "SQLCODE " SQLCODE " [" SQLWARN "]".
           STOP RUN.
