       IDENTIFICATION DIVISION.
       PROGRAM-ID. LONGVARNUM.
      * Pro*COBOL with a database: 1/3, a NUMBER of 40 digits, for a
      * host variable which needs all of them (Programmer's Guide
      * 10.2, 4-8; 8.0.5, 4-19). PHV-223.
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
       01 H PIC X(22).
           EXEC SQL VAR H IS VARNUM END-EXEC.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT 1 / 3 INTO :H FROM DUAL END-EXEC.
           DISPLAY "SQLCODE " SQLCODE.
           STOP RUN.
