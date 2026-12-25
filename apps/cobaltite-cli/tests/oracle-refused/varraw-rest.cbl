       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAVRRST.
      * A RAW of two bytes for a host variable of EXEC SQL VAR ... IS
      * VARRAW(4): it gets them and 2 in its length field, but no page
      * tells what the rest of its data gets (Pro*COBOL Programmer's
      * Guide 10.2, 4-8, 4-18, 4-19; 23, 4.1.2.22), the point USQ078.
      * run ends where the program uses those bytes, after the two
      * it got are shown; compiled and Java are refused at the SELECT,
      * as they keep no such mark of bytes not known (T0541).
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
           EXEC SQL SELECT HEXTORAW('4142') INTO :VR FROM DUAL
           END-EXEC.
           DISPLAY "GOT [" VR(3:2) "]".
           DISPLAY "NOT REFUSED [" VR "]".
           STOP RUN.
