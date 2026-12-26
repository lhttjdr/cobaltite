       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWBG.
      * A block of PL/SQL gives a RAW(4) host variable five bytes. The
      * value comes back whole and is refused: the guide has a longer
      * value cut with no exception (Pro*COBOL Programmer's Guide 26,
      * 6.1.3.2, 6.5.2) but not whether SQLWARN tells it (T0526).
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
               :RW := HEXTORAW('3132333435');
             END;
           END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
