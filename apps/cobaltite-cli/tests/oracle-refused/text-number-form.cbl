       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEXTNUMFORM.
      * Pro*COBOL with a database: a text beyond the range of a NUMBER
      * for a number, which no known rule converts (Programmer's Guide
      * 10.2, 4-31). PHV-253.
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
       01 B COMP-2 VALUE 7.0E0.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT '1E126' INTO :B FROM DUAL END-EXEC.
           DISPLAY "SQLCODE " SQLCODE.
           STOP RUN.
