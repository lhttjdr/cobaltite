       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONGSECOND.
      * Pro*COBOL with a database: 1/3 for the second of two host
      * variables, which needs all of its digits (Programmer's Guide
      * 10.2, 4-5): refused before the first is set. PHV-229.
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
       01 A PIC S9(4) COMP.
       01 H COMP-2.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT 1, 1 / 3 INTO :A, :H FROM DUAL END-EXEC.
           DISPLAY "SQLCODE " SQLCODE.
           STOP RUN.
