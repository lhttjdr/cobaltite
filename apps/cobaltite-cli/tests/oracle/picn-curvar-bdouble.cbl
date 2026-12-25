       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNCB.
      * NLS_LANG JA16SJIS, NLS_NCHAR AL16UTF16 (.database file).
      * A BINARY_DOUBLE of a cursor variable which a block opens,
      * fetched into PIC N: its first FETCH defines the column as
      * national (CHARSET_PICN=NCHAR_CHARSET, Pro*COBOL Developer's
      * Guide 26, 14.8.5), and the database writes it as characters,
      * 1.5E+000, as SELECT of one into a VARCHAR2 does.
      * Java, whose JDBC driver does not define the columns of a cursor
      * variable again (ORA-17028), does the same (convertedCell).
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
       01 CUR SQL-CURSOR.
       01 VTX PIC N(8).
       01 VTX-HEX REDEFINES VTX PIC X(16).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT TO_BINARY_DOUBLE(1.5) FROM DUAL;
             END;
           END-EXEC.
           EXEC SQL FETCH :CUR INTO :VTX END-EXEC.
           IF VTX-HEX =
               X'0031002E00350045002B003000300030'
               DISPLAY "BINARY_DOUBLE AS 1.5E+000"
           ELSE
               DISPLAY "BINARY_DOUBLE OTHERWISE"
           END-IF.
           EXEC SQL CLOSE :CUR END-EXEC.
           EXEC SQL FREE :CUR END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
