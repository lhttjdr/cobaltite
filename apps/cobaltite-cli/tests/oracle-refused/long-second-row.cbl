       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONGSECONDROW.
      * Pro*COBOL with a database: 1/3 in the second row of a host
      * table which needs all of its digits (Programmer's Guide 10.2,
      * 4-5, 7-6). PHV-229.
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
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 TA PIC S9(4) COMP OCCURS 2.
       01 TH COMP-2 OCCURS 2.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT K, 1 / (2 * K - 1) INTO :TA, :TH FROM
             (SELECT LEVEL K FROM DUAL CONNECT BY LEVEL < 3)
             ORDER BY K END-EXEC.
           DISPLAY "SQLCODE " SQLCODE.
           STOP RUN.
