       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPHV060.
      * Pro*COBOL with a database: FOR :n of 0. Rows of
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
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 R-ED PIC -(6)9.
       01 W8 PIC X(8).
       01 N-ED PIC -(9)9.9(4).
       01 I-ED PIC -(19)9.
       01 ROW-TEXT PIC X(80).
       01 ROW-IND PIC S9(4) COMP.
       01 T04-TT.
           05 T04-TK PIC S9(4) COMP OCCURS 3 TIMES.
           05 T04-TV PIC X(3) OCCURS 3 TIMES.
           05 T04-TI PIC S9(4) COMP OCCURS 3 TIMES.
           05 T04-TK2 PIC S9(4) COMP OCCURS 2 TIMES.
       01 T04-N PIC S9(4) COMP.
       01 T04-J PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * t04: FOR :n of 0 (10.2 7-13 says only: unsigned, not more than
      * the smallest table).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_T04'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_T04 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 11 TO T04-TK(1). MOVE 12 TO T04-TK(2). MOVE 13 TO
               T04-TK(3).
           MOVE "aaa" TO T04-TV(1). MOVE "bbb" TO T04-TV(2). MOVE "ccc"
               TO T04-TV(3).
           MOVE 0 TO T04-TI(1) T04-TI(2) T04-TI(3).
           MOVE 1 TO T04-TK2(1). MOVE 2 TO T04-TK2(2).
           MOVE 0 TO T04-N.
           EXEC SQL FOR :T04-N INSERT INTO CBL_T04 VALUES (:T04-TK,
             :T04-TV) END-EXEC.
           DISPLAY "after".
           EXEC SQL DECLARE T04-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_T04 ORDER BY K END-EXEC.
           EXEC SQL OPEN T04-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH T04-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE T04-R END-EXEC.
           EXEC SQL DROP TABLE CBL_T04 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
