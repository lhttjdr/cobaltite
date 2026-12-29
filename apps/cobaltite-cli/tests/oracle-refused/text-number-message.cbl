       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEXTNUMMESSAGE.
      * Pro*COBOL with a database: the message of ORA-03400, which is
      * known for a few types only. PHV-255.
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
           EXEC SQL SELECT '10F' INTO :B FROM DUAL END-EXEC.
           DISPLAY "SQLCODE " SQLCODE.
           DISPLAY SQLERRMC.
           STOP RUN.
