       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNT.
      * A host table of PIC N in a block of PL/SQL: its elements go as
      * national texts (Pro*COBOL Developer's Guide 26, 14.8.5), and a
      * PL/SQL table of national texts is not bound yet (T0282).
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
       01 TAB.
          05 T PIC N(2) OCCURS 2 TIMES.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
               DECLARE
                   TYPE NT IS TABLE OF NVARCHAR2(2)
                       INDEX BY BINARY_INTEGER;
                   V NT;
               BEGIN
                   V := :T;
               END;
           END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
