       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTSELERR.
      * Pro*COBOL with a database: SELECT_ERROR=NO: SELECT INTO which
      * finds more rows than it has room for (Programmer's Guide 10.2,
      * 7-5, 14-27). Rows of design/cases/procobol-host-variables.tsv.
      * The rows are read back by queries of the database, as text.
      * Only the database decides whether it can delete from the first
      * query: without it the program is refused there.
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
       01 T12-TT.
           05 T12-TK PIC S9(4) COMP OCCURS 3 TIMES.
           05 T12-TV PIC X(3) OCCURS 3 TIMES.
           05 T12-TI PIC S9(4) COMP OCCURS 3 TIMES.
           05 T12-TK2 PIC S9(4) COMP OCCURS 2 TIMES.
       01 T12-N PIC S9(4) COMP.
       01 T12-J PIC S9(4) COMP.
       01 U19-K PIC S9(4) COMP VALUE 9.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * t12: the same with SELECT_ERROR=NO (10.2 14-27).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_T12'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_T12 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_T12 VALUES (1,'v1') END-EXEC.
           EXEC SQL INSERT INTO CBL_T12 VALUES (2,'v2') END-EXEC.
           EXEC SQL INSERT INTO CBL_T12 VALUES (3,'v3') END-EXEC.
           EXEC SQL INSERT INTO CBL_T12 VALUES (4,'v4') END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 11 TO T12-TK(1). MOVE 12 TO T12-TK(2). MOVE 13 TO
               T12-TK(3).
           MOVE "aaa" TO T12-TV(1). MOVE "bbb" TO T12-TV(2). MOVE "ccc"
               TO T12-TV(3).
           MOVE 0 TO T12-TI(1) T12-TI(2) T12-TI(3).
           MOVE 1 TO T12-TK2(1). MOVE 2 TO T12-TK2(2).
           EXEC SQL SELECT K, V INTO :T12-TK, :T12-TV FROM CBL_T12 ORDER
             BY K END-EXEC.
           PERFORM SHOW.
           MOVE T12-TK(1) TO I-ED. DISPLAY "#" I-ED " " T12-TV(1).
           MOVE T12-TK(2) TO I-ED. DISPLAY "#" I-ED " " T12-TV(2).
           MOVE T12-TK(3) TO I-ED. DISPLAY "#" I-ED " " T12-TV(3).
           EXEC SQL DROP TABLE CBL_T12 END-EXEC.
      * u19: SELECT INTO of two rows, SELECT_ERROR=NO (10.2 14-27).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_U19'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_U19 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_U19 VALUES (1,'v1') END-EXEC.
           EXEC SQL INSERT INTO CBL_U19 VALUES (2,'v2') END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL SELECT K INTO :U19-K FROM CBL_U19 ORDER BY K
             END-EXEC.
           PERFORM SHOW.
           MOVE U19-K TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DROP TABLE CBL_U19 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
