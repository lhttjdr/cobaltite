       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPHV043.
      * Pro*COBOL with a database: indicator sent, with a space before
      * it in VALUES. Rows of design/cases/procobol-host-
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
       01 I01-K PIC S9(4) COMP.
       01 I01-V PIC X(4).
       01 I01-I PIC S9(4) COMP.
       01 I01-J PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * i01: indicator sent: -1 is NULL, 0 and more the value (10.2
      * 4-18, 5-2).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_I01'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_I01 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 1 TO I01-K. MOVE "ab" TO I01-V. MOVE -1 TO I01-I.
           EXEC SQL INSERT INTO CBL_I01 VALUES (:I01-K, :I01-V:I01-I)
             END-EXEC.
           PERFORM SHOW.
           MOVE 2 TO I01-K. MOVE 0 TO I01-I.
           EXEC SQL INSERT INTO CBL_I01 VALUES (:I01-K, :I01-V :I01-I)
             END-EXEC.
           PERFORM SHOW.
           MOVE 3 TO I01-K. MOVE 7 TO I01-I.
           EXEC SQL INSERT INTO CBL_I01 VALUES (:I01-K, :I01-V INDICATOR
             :I01-I) END-EXEC.
           PERFORM SHOW.
           MOVE I01-I TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DECLARE I01-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_I01 ORDER BY K END-EXEC.
           EXEC SQL OPEN I01-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH I01-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE I01-R END-EXEC.
           EXEC SQL DROP TABLE CBL_I01 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
