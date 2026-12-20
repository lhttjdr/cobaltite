       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAVDATE.
      * Pro*COBOL with a database, refused: what EXEC SQL VAR ... IS
      * DATE sends, its 7 bytes (G 4-4), which are not sent yet.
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
       01 D PIC X(7).
           EXEC SQL VAR D IS DATE END-EXEC.
       01 N PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE X"77C20A110E180D" TO D.
           EXEC SQL SELECT 1 INTO :N FROM DUAL WHERE SYSDATE > :D
           END-EXEC.
           DISPLAY SQLCODE.
           STOP RUN.
