       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORADATETIME.
      * Pro*COBOL with a database: the columns of dates, times, LOBs,
      * RAW and BOOLEAN into character host variables, which Oracle
      * converts with the NLS formats of the session (Pro*COBOL
      * Programmer's Guide 10.2, 4-36; 23, 4.12 and 4.13.5; SQL Language
      * Reference 23, 2-9). The same with the answers of datetime.toml.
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
       01 D PIC X(30).
       01 TS PIC X(30).
       01 TZ PIC X(40).
       01 IYM PIC X(10).
       01 IDS PIC X(30).
       01 C PIC X(30).
       01 NC PIC X(30).
       01 R PIC X(10).
       01 B PIC X(30).
       01 BO PIC X(10).
       01 BO-N PIC 9(4).
       01 SHORT-C PIC X(5).
       01 HI PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_DT';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_DT (D DATE, TS TIMESTAMP(3),
             TZ TIMESTAMP WITH TIME ZONE, IYM INTERVAL YEAR TO MONTH,
             IDS INTERVAL DAY TO SECOND, C CLOB, NC NCLOB, B BLOB,
             R RAW(4), BO BOOLEAN) END-EXEC.
           EXEC SQL INSERT INTO CBL_DT VALUES (
             DATE '2026-12-19', TIMESTAMP '2026-12-19 13:05:09.123',
             TIMESTAMP '2026-12-19 13:05:09.123 +09:00',
             INTERVAL '2-3' YEAR TO MONTH,
             INTERVAL '4 05:06:07.8' DAY TO SECOND,
             'a clob', 'a nclob', HEXTORAW('0102'),
             HEXTORAW('0102'), TRUE) END-EXEC.
           EXEC SQL COMMIT END-EXEC.
      * The default formats of the session.
           EXEC SQL SELECT D, TS, TZ, IYM, IDS, C, NC, R, BO
             INTO :D:HI, :TS:HI, :TZ:HI, :IYM:HI, :IDS:HI,
             :C:HI, :NC:HI, :R:HI, :BO:HI FROM CBL_DT END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "D   [" D "]"
           DISPLAY "TS  [" TS "]"
           DISPLAY "TZ  [" TZ "]"
           DISPLAY "IYM [" IYM "]"
           DISPLAY "IDS [" IDS "]"
           DISPLAY "C   [" C "]"
           DISPLAY "NC  [" NC "]"
           DISPLAY "R   [" R "]"
           DISPLAY "BO  [" BO "]"
      * A BOOLEAN into a PIC 9.
           EXEC SQL SELECT BO INTO :BO-N:HI FROM CBL_DT END-EXEC.
           DISPLAY "BO-N " BO-N.
      * A CLOB longer than its host variable: cut, its length in the
      * indicator.
           EXEC SQL SELECT C INTO :SHORT-C:HI FROM CBL_DT END-EXEC.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SHORT [" SHORT-C "] HI " HI " CODE" SHOWN-N
             " WARN[" SQLWARN1 "]"
      * A CLOB comes whole: one of 5000 characters is cut to the host
      * variable, and the indicator has 5000.
           EXEC SQL UPDATE CBL_DT SET C = RPAD(TO_CLOB('x'), 5000, 'x')
             WHERE TS IS NOT NULL END-EXEC.
           EXEC SQL SELECT C INTO :SHORT-C:HI FROM CBL_DT END-EXEC.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "LONG [" SHORT-C "] HI " HI " CODE" SHOWN-N
             " WARN[" SQLWARN1 "]"
      * LONG RAW is hexadecimal characters too.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_LR';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_LR (L LONG RAW) END-EXEC.
           EXEC SQL INSERT INTO CBL_LR VALUES (HEXTORAW('ABCD'))
           END-EXEC.
           EXEC SQL SELECT L INTO :R:HI FROM CBL_LR END-EXEC.
           DISPLAY "LR  [" R "]"
           EXEC SQL DROP TABLE CBL_LR END-EXEC.
      * The formats of the session do the conversion, both ways.
           EXEC SQL ALTER SESSION SET NLS_DATE_FORMAT =
             'YYYY-MM-DD HH24:MI:SS' END-EXEC.
           EXEC SQL ALTER SESSION SET NLS_TIMESTAMP_FORMAT =
             'YYYY-MM-DD HH24:MI:SS.FF3' END-EXEC.
           EXEC SQL ALTER SESSION SET NLS_TIMESTAMP_TZ_FORMAT =
             'YYYY-MM-DD HH24:MI:SS.FF3 TZR' END-EXEC.
           EXEC SQL SELECT D, TS, TZ INTO :D:HI, :TS:HI, :TZ:HI
             FROM CBL_DT END-EXEC.
           DISPLAY "D2  [" D "]"
           DISPLAY "TS2 [" TS "]"
           DISPLAY "TZ2 [" TZ "]"
           MOVE "2026-12-20 08:00:00" TO D.
           EXEC SQL UPDATE CBL_DT SET D = :D WHERE TS IS NOT
             NULL END-EXEC.
           EXEC SQL SELECT D INTO :D:HI FROM CBL_DT END-EXEC.
           DISPLAY "D3  [" D "]"
      * A BLOB has no conversion to a character: ORA-00932.
           EXEC SQL SELECT B INTO :B:HI FROM CBL_DT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP TABLE CBL_DT END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
