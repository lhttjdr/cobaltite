       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPLANE.
      * NLS_LANG JA16SJIS, NLS_NCHAR AL16UTF16
      * (nchar-plane16-picn.database): U+100041 of NVARCHAR2 into
      * PIC N, which holds UTF-16, is its two halves (G 12.2, 4-33).
      * No character of the private use planes stands for bytes of
      * JA16SJIS (T0271).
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
       01 TXT PIC N(4).
       01 TXT-HEX REDEFINES TXT PIC X(8).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT UNISTR('\DBC0\DC41') INTO :TXT FROM DUAL
           END-EXEC.
           IF TXT-HEX = X'DBC0DC4100200020'
               DISPLAY "UTF-16"
           ELSE
               DISPLAY "NOT UTF-16"
           END-IF.
           STOP RUN.
