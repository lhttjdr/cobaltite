       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPHV032.
      * Pro*COBOL with a database: VARCHAR=YES: a group of two items
      * of level 49 is a VARCHAR; of level 48 it is a group. Rows of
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
       01 C10-A.
           49 C10-A-L PIC S9(4) COMP.
           49 C10-A-T PIC X(10).
       01 C10-G.
           48 C10-G-L PIC S9(4) COMP.
           48 C10-G-T PIC X(10).
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * c10: VARCHAR=YES: a group of two items of level 49 is a
      * VARCHAR; of level 48 it is a group (10.2 4-21, 4-22, 14-31).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_C10'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_C10 (I NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           MOVE 2 TO C10-A-L C10-G-L. MOVE "abcd" TO C10-A-T C10-G-T.
           EXEC SQL INSERT INTO CBL_C10 VALUES (1, :C10-A) END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_C10 VALUES (:C10-G) END-EXEC.
           PERFORM SHOW.
           MOVE 0 TO C10-A-L. MOVE SPACES TO C10-A-T.
           EXEC SQL SELECT 'xyz' INTO :C10-A FROM DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C10-A-T(1:3) "]".
           MOVE C10-A-L TO I-ED. DISPLAY "#" I-ED.
           EXEC SQL DECLARE C10-R CURSOR FOR SELECT I||' ['||V||']' FROM
             CBL_C10 ORDER BY I END-EXEC.
           EXEC SQL OPEN C10-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH C10-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE C10-R END-EXEC.
           EXEC SQL DROP TABLE CBL_C10 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
