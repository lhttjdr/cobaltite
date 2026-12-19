       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORABEYOND.
      * Pro*COBOL with a database, refused: where a scrollable cursor is
      * after a FETCH beyond its rows (Pro*COBOL 23, 5.6.1.3).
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
       01 V PIC S9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DECLARE C1 SCROLL CURSOR FOR
             SELECT LEVEL FROM DUAL CONNECT BY LEVEL <= 5 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH LAST C1 INTO :V END-EXEC.
           EXEC SQL FETCH NEXT C1 INTO :V END-EXEC.
           EXEC SQL FETCH CURRENT C1 INTO :V END-EXEC.
           STOP RUN.
