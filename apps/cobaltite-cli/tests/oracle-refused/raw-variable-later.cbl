       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARAWVL.
      * The first FETCH of a cursor variable puts its column into
      * PIC X, so it leaves a RAW column as hexadecimal characters
      * (Pro*COBOL Programmer's Guide 10.2, Table 4-9 on 4-31, note
      * 3); a later FETCH into a VARRAW, which takes the bytes, is
      * refused before it fetches, with run, compiled and in Java.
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
       01 VR PIC X(6).
           EXEC SQL VAR VR IS VARRAW(4) END-EXEC.
       01 HX PIC X(8).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :CUR END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :CUR FOR SELECT HEXTORAW('0102') FROM DUAL
                 UNION ALL SELECT HEXTORAW('0304') FROM DUAL;
             END;
           END-EXEC.
           EXEC SQL FETCH :CUR INTO :HX END-EXEC.
           DISPLAY "FETCHED INTO PIC X".
           EXEC SQL FETCH :CUR INTO :VR END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
