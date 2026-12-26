       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWTB.
      * A host table of EXEC SQL VAR ... IS LONG RAW in a block of
      * PL/SQL: Table 6-1 of the Pro*COBOL Programmer's Guide 10.2
      * (6-11) has PL/SQL tables for host tables of RAW, VARRAW and LONG
      * VARRAW (tests/oracle/rawtable.cbl), but none for LONG RAW:
      * refused before the block runs, with run, compiled and in Java
      * (T0656).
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
       01 RT.
          05 RW PIC X(4) OCCURS 3 VALUE "ABCD".
           EXEC SQL VAR RW IS LONG RAW(4) END-EXEC.
       01 N PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               :N := UTL_RAW.LENGTH(:RW(1));
             END;
           END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
