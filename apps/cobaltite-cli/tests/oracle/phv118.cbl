       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPHV118.
      * Pro*COBOL with a database: FOR :n EXECUTE with n equal to the
      * table. Rows of design/cases/procobol-host-variables.tsv. The
      * rows are read back by queries of the database, as text. Only
      * the database decides whether it can delete from the first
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
       01 M05-TT.
           05 M05-TK PIC S9(4) COMP OCCURS 3 TIMES.
           05 M05-TV PIC X(3) OCCURS 3 TIMES.
           05 M05-TI PIC S9(4) COMP OCCURS 3 TIMES.
           05 M05-TK2 PIC S9(4) COMP OCCURS 2 TIMES.
       01 M05-N PIC S9(4) COMP.
       01 M05-J PIC S9(4) COMP.
       01 M05-ST PIC X(60).
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * m05: FOR :n EXECUTE with n equal to the table (10.2 7-12,
      * 9-23).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_M05'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_M05 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 11 TO M05-TK(1). MOVE 12 TO M05-TK(2). MOVE 13 TO
               M05-TK(3).
           MOVE "aaa" TO M05-TV(1). MOVE "bbb" TO M05-TV(2). MOVE "ccc"
               TO M05-TV(3).
           MOVE 0 TO M05-TI(1) M05-TI(2) M05-TI(3).
           MOVE 1 TO M05-TK2(1). MOVE 2 TO M05-TK2(2).
           MOVE "INSERT INTO CBL_M05 VALUES (:a, :b)" TO M05-ST.
           EXEC SQL PREPARE M05S1 FROM :M05-ST END-EXEC.
           MOVE 3 TO M05-N.
           EXEC SQL FOR :M05-N EXECUTE M05S1 USING :M05-TK, :M05-TV
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE M05-R CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_M05 ORDER BY K END-EXEC.
           EXEC SQL OPEN M05-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH M05-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE M05-R END-EXEC.
           EXEC SQL DROP TABLE CBL_M05 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
