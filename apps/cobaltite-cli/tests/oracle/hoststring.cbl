       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTSTRING.
      * Pro*COBOL with a database: VAR IS VARCHAR2 and STRING of PIC
      * X. Rows of design/cases/procobol-host-variables.tsv. The rows
      * are read back by queries of the database, as text. Only the
      * database decides whether it can delete from the first query:
      * without it the program is refused there.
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
       01 C19-A PIC X(6) VALUE "ab".
           EXEC SQL VAR C19-A IS VARCHAR2(6) END-EXEC.
       01 C19-S PIC X(6).
           EXEC SQL VAR C19-S IS STRING(6) END-EXEC.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * c19: VAR IS VARCHAR2 and STRING of PIC X (10.2 4-7, 4-36).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_C19'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_C19 (V VARCHAR2(6)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL INSERT INTO CBL_C19 VALUES (:C19-A) END-EXEC.
           PERFORM SHOW.
           MOVE "zzzzzz" TO C19-S.
           EXEC SQL SELECT 'abc' INTO :C19-S FROM DUAL END-EXEC.
           PERFORM SHOW.
           IF C19-S(1:4) = X"61626300" DISPLAY "ended".
           MOVE X"616200636465" TO C19-S.
           EXEC SQL INSERT INTO CBL_C19 VALUES (:C19-S) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE C19-R CURSOR FOR SELECT
             '['||V||'] '||LENGTHB(V) FROM CBL_C19 END-EXEC.
           EXEC SQL OPEN C19-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH C19-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE C19-R END-EXEC.
           EXEC SQL DROP TABLE CBL_C19 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
