       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTMF.
      * Pro*COBOL with a database: COMP-5 and native floating point at
      * their limits (Programmer's Guide 10.2, 4-5, 4-12). Rows of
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
       01 N06-A PIC S9(4) COMP-5.
       01 N06-B PIC S9(9) COMP-5.
       01 N06-D PIC S9(18) COMP-5.
       01 P10-A PIC S9(4) COMP-5.
       01 P10-B PIC S9(9) COMP-5.
       01 P10-D PIC S9(18) COMP-5.
       01 P14-B COMP-2.
       01 P14-D COMP-2.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * n06: COMP-5 sent and fetched (10.2 4-12).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_N06'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_N06 (A NUMBER, B NUMBER, D NUMBER)
             END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE -1234 TO N06-A. MOVE 123456789 TO N06-B. MOVE
               -123456789012345678 TO N06-D.
           EXEC SQL INSERT INTO CBL_N06 VALUES (:N06-A, :N06-B, :N06-D)
             END-EXEC.
           PERFORM SHOW.
           MOVE 0 TO N06-A N06-B N06-D.
           EXEC SQL SELECT A, B, D INTO :N06-A, :N06-B, :N06-D FROM
             CBL_N06 END-EXEC.
           PERFORM SHOW.
           MOVE N06-A TO I-ED. DISPLAY "#" I-ED.
           MOVE N06-B TO I-ED. DISPLAY "#" I-ED.
           MOVE N06-D TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DECLARE N06-R CURSOR FOR SELECT A||' '||B||' '||D
             FROM CBL_N06 END-EXEC.
           EXEC SQL OPEN N06-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH N06-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE N06-R END-EXEC.
           EXEC SQL DROP TABLE CBL_N06 END-EXEC.
      * p10: limits of COMP-5 fetched (10.2 4-5).
           EXEC SQL SELECT -32768, 2147483647, -9223372036854775808 INTO
             :P10-A, :P10-B, :P10-D FROM DUAL END-EXEC.
           PERFORM SHOW.
           MOVE P10-A TO I-ED. DISPLAY "#" I-ED.
           MOVE P10-B TO I-ED. DISPLAY "#" I-ED.
           MOVE P10-D TO I-ED. DISPLAY "#" I-ED.
      * p14: large and small numbers in COMP-2 (10.2 4-5).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_P14'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_P14 (A NUMBER, B NUMBER) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL SELECT 1E22, 1E-22 INTO :P14-B, :P14-D FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT COUNT(*) INTO :P10-B FROM DUAL
             WHERE :P14-B = 1E22 AND :P14-D = 1E-22 END-EXEC.
           MOVE P10-B TO I-ED. DISPLAY "#" I-ED.
           MOVE 1.0E+30 TO P14-B. MOVE 1.0E-30 TO P14-D.
           EXEC SQL INSERT INTO CBL_P14 VALUES (:P14-B, :P14-D)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE P14-R CURSOR FOR SELECT
             TO_CHAR(A,'9.999EEEE')||TO_CHAR(B,'9.999EEEE') FROM CBL_P14
             END-EXEC.
           EXEC SQL OPEN P14-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH P14-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE P14-R END-EXEC.
           EXEC SQL DROP TABLE CBL_P14 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
