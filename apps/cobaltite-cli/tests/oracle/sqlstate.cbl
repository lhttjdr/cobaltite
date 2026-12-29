       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORASQLSTATE.
      * Pro*COBOL with a database: SQLSTATE beside errors in rows and
      * warnings (Programmer's Guide 10.2, 8-6, 8-22 to 8-24). Rows of
      * design/cases/procobol-host-variables.tsv. The rows are read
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
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 R-ED PIC -(6)9.
       01 W8 PIC X(8).
       01 N-ED PIC -(9)9.9(4).
       01 I-ED PIC -(19)9.
       01 ROW-TEXT PIC X(80).
       01 ROW-IND PIC S9(4) COMP.
       01 SQLSTATE PIC X(5).
       01 S01-K PIC S9(4) COMP.
       01 S01-T.
           05 S01-TV PIC S9(4) COMP OCCURS 3 TIMES.
           EXEC SQL END DECLARE SECTION END-EXEC.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * s01: SQLSTATE of an error in a row, a number too large, NULLs
      * left out (10.2 8-6, Table 8-4 on 8-22 to 8-24).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_S01'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_S01 (K NUMBER, V NUMBER) END-EXEC.
           EXEC SQL INSERT INTO CBL_S01 VALUES (1, NULL) END-EXEC.
           EXEC SQL INSERT INTO CBL_S01 VALUES (1, 5) END-EXEC.
           EXEC SQL INSERT INTO CBL_S01 VALUES (2, 6) END-EXEC.
           EXEC SQL INSERT INTO CBL_S01 VALUES (3, 7) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL SELECT 12 / (2 - LEVEL) INTO :S01-TV FROM DUAL
             CONNECT BY LEVEL < 4 END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           DISPLAY SQLSTATE.
           EXEC SQL SELECT 70000 INTO :S01-K FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           DISPLAY SQLSTATE.
           EXEC SQL SELECT COUNT(V) INTO :S01-K FROM CBL_S01 END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           DISPLAY SQLSTATE.
           EXEC SQL SELECT 1 INTO :S01-K FROM DUAL END-EXEC.
           MOVE SQLCODE TO I-ED. DISPLAY "#" I-ED.
           DISPLAY SQLSTATE.
           EXEC SQL DROP TABLE CBL_S01 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
