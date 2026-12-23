       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICNBIN.
      * NLS_LANG JA16SJIS, NLS_NCHAR AL16UTF16 (.database file).
      * BINARY_FLOAT and BINARY_DOUBLE of a cursor and of SELECT INTO,
      * fetched into PIC N: defined as national (CHARSET_PICN=
      * NCHAR_CHARSET, Pro*COBOL Developer's Guide 26, 14.8.5), the
      * database writes them as characters, 1.5E+000. Java converts
      * them through the database as well (convertedCell); NULL stays
      * NULL.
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
       01 VTX PIC N(8).
       01 VTX-HEX REDEFINES VTX PIC X(16).
       01 VNL PIC N(8).
       01 VNL-IND PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR
             SELECT TO_BINARY_FLOAT(1.5), CAST(NULL AS BINARY_DOUBLE)
             FROM DUAL END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :VTX, :VNL:VNL-IND END-EXEC.
           IF VTX-HEX =
               X'0031002E00350045002B003000300030'
               DISPLAY "BINARY_FLOAT AS 1.5E+000"
           ELSE
               DISPLAY "BINARY_FLOAT OTHERWISE"
           END-IF.
           MOVE VNL-IND TO SHOWN-N.
           DISPLAY "NULL" SHOWN-N.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL SELECT TO_BINARY_DOUBLE(0.5) INTO :VTX FROM DUAL
           END-EXEC.
           IF VTX-HEX =
               X'0035002E00300045002D003000300031'
               DISPLAY "BINARY_DOUBLE AS 5.0E-001"
           ELSE
               DISPLAY "BINARY_DOUBLE OTHERWISE"
           END-IF.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
