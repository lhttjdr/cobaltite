       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPHV111.
      * Pro*COBOL with a database: method 2 with host tables and FOR.
      * Rows of design/cases/procobol-host-variables.tsv. The rows are
      * read back by queries of the database, as text. Only the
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
       01 D02-TT.
           05 D02-TK PIC S9(4) COMP OCCURS 3 TIMES.
           05 D02-TV PIC X(3) OCCURS 3 TIMES.
           05 D02-TI PIC S9(4) COMP OCCURS 3 TIMES.
           05 D02-TK2 PIC S9(4) COMP OCCURS 2 TIMES.
       01 D02-N PIC S9(4) COMP.
       01 D02-J PIC S9(4) COMP.
       01 D02-ST PIC X(60).
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * d02: method 2 with host tables and FOR (10.2 9-23, 7-12).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_D02'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_D02 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 11 TO D02-TK(1). MOVE 12 TO D02-TK(2). MOVE 13 TO
               D02-TK(3).
           MOVE "aaa" TO D02-TV(1). MOVE "bbb" TO D02-TV(2). MOVE "ccc"
               TO D02-TV(3).
           MOVE 0 TO D02-TI(1) D02-TI(2) D02-TI(3).
           MOVE 1 TO D02-TK2(1). MOVE 2 TO D02-TK2(2).
           MOVE "INSERT INTO CBL_D02 VALUES (:a, :b)" TO D02-ST.
           EXEC SQL PREPARE D02S1 FROM :D02-ST END-EXEC.
           MOVE 2 TO D02-N.
           EXEC SQL FOR :D02-N EXECUTE D02S1 USING :D02-TK, :D02-TV
             END-EXEC.
           PERFORM SHOW.
           MOVE "UPDATE CBL_D02 SET V = :a WHERE K = :b" TO D02-ST.
           EXEC SQL PREPARE D02S1 FROM :D02-ST END-EXEC.
           EXEC SQL EXECUTE D02S1 USING :D02-TV, :D02-TK2 END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE D02-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_D02 ORDER BY K END-EXEC.
           EXEC SQL OPEN D02-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH D02-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE D02-R END-EXEC.
           EXEC SQL DROP TABLE CBL_D02 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
