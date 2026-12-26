       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWBS.
      * A block of PL/SQL gives a RAW(4) host variable two bytes: no
      * page tells what the other two get, the point USQ070 (Pro*COBOL
      * Programmer's Guide 10.2, 4-6, Table 4-9 on 4-31; T0526).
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
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 RW PIC X(4) VALUE "ABCD".
           EXEC SQL VAR RW IS RAW(4) END-EXEC.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               :RW := HEXTORAW('3132');
             END;
           END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
