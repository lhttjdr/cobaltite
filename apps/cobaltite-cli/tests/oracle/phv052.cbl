       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPHV052.
      * Pro*COBOL with a database: a group with a group of indicators,
      * fewer than its items. Rows of design/cases/procobol-host-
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
       01 I10-G.
           05 I10-A PIC X(2) VALUE "aa".
           05 I10-B PIC S9(4) COMP VALUE 5.
           05 I10-D PIC X(2) VALUE "dd".
       01 I10-GI.
           05 I10-AI PIC S9(4) COMP.
           05 I10-BI PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * i10: a group with a group of indicators, fewer than its items
      * (10.2 4-20).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_I10'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_I10 (A VARCHAR2(2), B NUMBER, D
             VARCHAR2(2)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL SELECT NULL, NULL, 'x' INTO :I10-G:I10-GI FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" I10-D "]".
           MOVE I10-AI TO I-ED. DISPLAY "#" I-ED.
           MOVE I10-BI TO I-ED. DISPLAY "#" I-ED.
           MOVE "qq" TO I10-A. MOVE 6 TO I10-B. MOVE 0 TO I10-AI. MOVE
               -1 TO I10-BI.
           EXEC SQL INSERT INTO CBL_I10 VALUES (:I10-G:I10-GI) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE I10-R CURSOR FOR SELECT A||' '||B||' '||D
             FROM CBL_I10 END-EXEC.
           EXEC SQL OPEN I10-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH I10-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE I10-R END-EXEC.
           EXEC SQL DROP TABLE CBL_I10 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
