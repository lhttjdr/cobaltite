       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWBL.
      * A host variable of EXEC SQL VAR ... IS VARRAW IN OUT in a
      * block of PL/SQL: Cobaltite does not bind RAW host variables
      * in blocks yet (T0516), so the block is refused before it
      * runs, with run, compiled and in Java.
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
       01 VR PIC X(6).
           EXEC SQL VAR VR IS VARRAW(4) END-EXEC.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE X"00020102ABFF" TO VR.
           EXEC SQL EXECUTE
             BEGIN
               :VR := UTL_RAW.CONCAT(:VR, HEXTORAW('03'));
             END;
           END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
