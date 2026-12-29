       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEXTNUMDOUBLE.
      * Pro*COBOL with a database: a BINARY_DOUBLE for a number, which
      * Oracle converts by no rule that is known (Programmer's Guide
      * 10.2, 4-31). PHV-256.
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
       01 B PIC S9(4) COMP VALUE 7.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT CAST(1.5 AS BINARY_DOUBLE) INTO :B
             FROM DUAL END-EXEC.
           DISPLAY "SQLCODE " SQLCODE.
           STOP RUN.
