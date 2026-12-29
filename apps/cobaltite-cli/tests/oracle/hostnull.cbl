       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTNULL.
      * Pro*COBOL with a database: NULL for a host variable without an
      * indicator is ORA-01405, also in the second row of a table
      * (Programmer's Guide 10.2, 4-20, 7-7, 14-30). The program does
      * not look at SQLERRD. Rows of design/cases/procobol-host-
      * variables.tsv. The rows are read back by queries of the
      * database, as text. Only the database decides whether it can
      * delete from the first query: without it the program is refused
      * there.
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
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 R-ED PIC -(6)9.
       01 W8 PIC X(8).
       01 N-ED PIC -(9)9.9(4).
       01 I-ED PIC -(19)9.
       01 ROW-TEXT PIC X(80).
       01 ROW-IND PIC S9(4) COMP.
       01 P04-K PIC S9(4) COMP.
       01 P04-V PIC X(4).
       01 P04-I PIC S9(4) COMP.
       01 P04-J PIC S9(4) COMP.
       01 P05-TT.
           05 P05-TK PIC S9(4) COMP OCCURS 3 TIMES.
           05 P05-TV PIC X(3) OCCURS 3 TIMES.
           05 P05-TI PIC S9(4) COMP OCCURS 3 TIMES.
           05 P05-TK2 PIC S9(4) COMP OCCURS 2 TIMES.
       01 P05-N PIC S9(4) COMP.
       01 P05-J PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * p04: NULL without an indicator in a program without SQLERRD
      * (10.2 4-20, 14-30: ORA-01405).
           MOVE "zz" TO P04-V.
           EXEC SQL SELECT NULL INTO :P04-V FROM DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" P04-V "]" SQLERRMC(1:9).
      * p05: NULL in row 2 of a table without indicators, no SQLERRD
      * (10.2 7-4, 7-7).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_P05'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_P05 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_P05 VALUES (1,'v1') END-EXEC.
           EXEC SQL INSERT INTO CBL_P05 VALUES (2,'v2') END-EXEC.
           EXEC SQL INSERT INTO CBL_P05 VALUES (3,'v3') END-EXEC.
           EXEC SQL UPDATE CBL_P05 SET V = NULL WHERE K = 2 END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 11 TO P05-TK(1). MOVE 12 TO P05-TK(2). MOVE 13 TO
               P05-TK(3).
           MOVE "aaa" TO P05-TV(1). MOVE "bbb" TO P05-TV(2). MOVE "ccc"
               TO P05-TV(3).
           MOVE 0 TO P05-TI(1) P05-TI(2) P05-TI(3).
           MOVE 1 TO P05-TK2(1). MOVE 2 TO P05-TK2(2).
           EXEC SQL SELECT K, V INTO :P05-TK, :P05-TV FROM CBL_P05 ORDER
             BY K END-EXEC.
           PERFORM SHOW.
           MOVE P05-TK(1) TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DROP TABLE CBL_P05 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " W8.
