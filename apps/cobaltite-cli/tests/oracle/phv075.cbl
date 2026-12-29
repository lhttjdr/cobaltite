       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPHV075.
      * Pro*COBOL with a database: a group with tables, its group of
      * indicator tables. Rows of design/cases/procobol-host-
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
       01 T19-G.
           05 T19-GK PIC S9(4) COMP OCCURS 3 TIMES.
           05 T19-GV PIC X(2) OCCURS 3 TIMES.
       01 T19-GI.
           05 T19-GKI PIC S9(4) COMP OCCURS 3 TIMES.
           05 T19-GVI PIC S9(4) COMP OCCURS 3 TIMES.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * t19: a group with tables, its group of indicator tables (10.2
      * 4-17, 7-4).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_T19'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_T19 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 1 TO T19-GK(1). MOVE 2 TO T19-GK(2). MOVE 3 TO
               T19-GK(3).
           MOVE "a" TO T19-GV(1). MOVE "b" TO T19-GV(2). MOVE "c" TO
               T19-GV(3).
           MOVE 0 TO T19-GKI(1) T19-GKI(2) T19-GKI(3) T19-GVI(1)
               T19-GVI(2). MOVE -1 TO T19-GVI(3).
           EXEC SQL INSERT INTO CBL_T19 VALUES (:T19-G:T19-GI) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE T19-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_T19 ORDER BY K END-EXEC.
           EXEC SQL OPEN T19-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH T19-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE T19-R END-EXEC.
           EXEC SQL DROP TABLE CBL_T19 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
