       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORATXTBW.
      * A block of PL/SQL gives a PIC X(5) six characters: they are cut
      * with no exception (Pro*COBOL Programmer's Guide 26, 6.1.3.2),
      * but no guide tells whether SQLWARN tells it, which this program
      * looks at.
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
       01 TX PIC X(5) VALUE "xyz".
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               :TX := 'abcdef';
             END;
           END-EXEC.
           DISPLAY "NOT REFUSED " SQLWARN.
           STOP RUN.
