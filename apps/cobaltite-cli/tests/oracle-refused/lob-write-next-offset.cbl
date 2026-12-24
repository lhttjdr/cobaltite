       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAUSQ03.
      * A temporary CLOB of the database: WRITE NEXT with an offset,
      * whose data follow those of the WRITE before, which no manual
      * settles (USQ003, Pro*COBOL Programmer's Guide 10.2, 13-20):
      * refused with run, compiled and in Java.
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
       01 TL SQL-CLOB.
       01 AMT PIC S9(9) COMP.
       01 LEN PIC S9(9) COMP.
       01 OFF PIC S9(9) COMP.
       01 BUF PIC X(5).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :TL END-EXEC.
           EXEC SQL LOB CREATE TEMPORARY :TL END-EXEC.
           MOVE 7 TO AMT.
           MOVE 3 TO LEN.
           MOVE 1 TO OFF.
           MOVE "ABC" TO BUF.
           EXEC SQL LOB WRITE FIRST :AMT FROM :BUF WITH LENGTH :LEN
               INTO :TL END-EXEC.
           EXEC SQL LOB WRITE NEXT :AMT FROM :BUF WITH LENGTH :LEN
               INTO :TL AT :OFF END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
