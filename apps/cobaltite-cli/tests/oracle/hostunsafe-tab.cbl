       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTUNSAFETAB.
      * Pro*COBOL with a database: UNSAFE_NULL=YES with tables. Rows
      * of design/cases/procobol-host-variables.tsv. The rows are read
      * back by queries of the database, as text. Only the database
      * decides whether it can delete from the first query: without it
      * the program is refused there.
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
       01 P07-TT.
           05 P07-TK PIC S9(4) COMP OCCURS 3 TIMES.
           05 P07-TV PIC X(3) OCCURS 3 TIMES.
           05 P07-TI PIC S9(4) COMP OCCURS 3 TIMES.
           05 P07-TK2 PIC S9(4) COMP OCCURS 2 TIMES.
       01 P07-N PIC S9(4) COMP.
       01 P07-J PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * p07: UNSAFE_NULL=YES with tables (10.2 7-4, 7-7).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_P07'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_P07 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_P07 VALUES (1,'v1') END-EXEC.
           EXEC SQL INSERT INTO CBL_P07 VALUES (2,'v2') END-EXEC.
           EXEC SQL INSERT INTO CBL_P07 VALUES (3,'v3') END-EXEC.
           EXEC SQL UPDATE CBL_P07 SET V = NULL WHERE K = 2 END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 11 TO P07-TK(1). MOVE 12 TO P07-TK(2). MOVE 13 TO
               P07-TK(3).
           MOVE "aaa" TO P07-TV(1). MOVE "bbb" TO P07-TV(2). MOVE "ccc"
               TO P07-TV(3).
           MOVE 0 TO P07-TI(1) P07-TI(2) P07-TI(3).
           MOVE 1 TO P07-TK2(1). MOVE 2 TO P07-TK2(2).
           EXEC SQL SELECT K, V INTO :P07-TK, :P07-TV FROM CBL_P07 ORDER
             BY K END-EXEC.
           PERFORM SHOW.
           MOVE P07-TK(1) TO I-ED. DISPLAY "#" I-ED.
           MOVE P07-TK(2) TO I-ED. DISPLAY "#" I-ED.
           MOVE P07-TK(3) TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DROP TABLE CBL_P07 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
