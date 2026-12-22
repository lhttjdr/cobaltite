       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPLANE.
      * NLS_LANG JA16SJIS (nchar-plane16-picx.database): U+100041 of
      * NVARCHAR2 into PIC X is a character which JA16SJIS does not
      * have, which Oracle puts as its replacement character X'8148'
      * (Globalization Support Guide 19, GUID-372A5104). No character
      * of the private use planes stands for bytes (T0271).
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
       01 TXT PIC X(8).
       01 TXT-HEX REDEFINES TXT PIC X(8).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT UNISTR('\DBC0\DC41') INTO :TXT FROM DUAL
           END-EXEC.
           IF TXT-HEX = X'8148202020202020'
               DISPLAY "REPLACED"
           ELSE
               DISPLAY "NOT REPLACED"
           END-IF.
           STOP RUN.
