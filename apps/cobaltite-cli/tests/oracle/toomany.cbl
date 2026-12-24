       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORATOOMANY.
      * Pro*COBOL with a database: SELECT INTO host tables which finds
      * more rows than they have is SQL-02112 (Pro*COBOL Programmer's
      * Guide 23, 7-5; SELECT_ERROR, 14-40). What SQLERRD(3) has then no
      * manual tells (docs/using/input/databases.md), so this program
      * ignores it (oracle-refused/select-too-many); also toomany.toml.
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
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 OUT-ROWS.
          05 GOT PIC S9(4) OCCURS 4.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT LEVEL INTO :GOT FROM DUAL
             CONNECT BY LEVEL <= 5 END-EXEC.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
