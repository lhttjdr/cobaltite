       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTFLOAT.
      * Pro*COBOL with a database: COMP-1 of 0.1 sent to a NUMBER
      * column, IEEE floating point. Rows of design/cases/procobol-
      * host-variables.tsv. The rows are read back by queries of the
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
       01 N05-A COMP-1.
       01 N05-B COMP-2.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * n05: COMP-1 of 0.1 sent to NUMBER and BINARY_FLOAT (10.2 4-5
      * (binary, not decimal); measured).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_N05'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_N05 (A NUMBER, B NUMBER, D
             BINARY_FLOAT) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 0.1 TO N05-A. MOVE 0.1 TO N05-B.
           EXEC SQL INSERT INTO CBL_N05 VALUES (:N05-A, :N05-B, :N05-A)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE N05-R CURSOR FOR SELECT A||' '||B FROM
             CBL_N05 END-EXEC.
           EXEC SQL OPEN N05-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH N05-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE N05-R END-EXEC.
           EXEC SQL DROP TABLE CBL_N05 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
