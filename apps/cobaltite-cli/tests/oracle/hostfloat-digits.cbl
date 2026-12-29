       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTFLOAT-DIGITS.
      * Pro*COBOL with a database: the bytes of IEEE COMP-2 and COMP-1
      * after numbers of 2 to 40 digits, which are those that the
      * client of Oracle makes, often not the nearest (Programmer's
      * Guide 10.2, 4-5). PHV-246. The rows are read back by queries
      * of the database, as text. Only the database decides whether it
      * can delete from the first query: without it the program is
      * refused there.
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
       01 D01-G.
          05 D01-B COMP-2 OCCURS 8.
       01 D01-GX REDEFINES D01-G.
          05 D01-BX PIC X(8) OCCURS 8.
           EXEC SQL VAR D01-BX IS RAW(8) END-EXEC.
       01 D01-F COMP-1.
       01 D01-FX REDEFINES D01-F PIC X(4).
           EXEC SQL VAR D01-FX IS RAW(4) END-EXEC.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * d01: fetched; sent as RAW.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_D01'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_D01 (K NUMBER, B RAW(8)) END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL SELECT V INTO :D01-B FROM (
             SELECT 1 K, 1.9 V FROM DUAL
             UNION ALL SELECT 2, .35 FROM DUAL
             UNION ALL SELECT 3, .57 FROM DUAL
             UNION ALL SELECT 4, .7 FROM DUAL
             UNION ALL SELECT 5, 18014398509481986 FROM DUAL
             UNION ALL SELECT 6, 9.9E125 FROM DUAL
             UNION ALL SELECT 7, 1/3 FROM DUAL
             UNION ALL SELECT 8, 12/7 FROM DUAL) ORDER BY K END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_D01 VALUES (1, :D01-BX) END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT 12/7 INTO :D01-F FROM DUAL END-EXEC.
           EXEC SQL INSERT INTO CBL_D01 VALUES (2, :D01-FX) END-EXEC.
           PERFORM SHOW.
           EXEC SQL EXECUTE BEGIN :D01-F := 16777217; END; END-EXEC.
           EXEC SQL INSERT INTO CBL_D01 VALUES (3, :D01-FX) END-EXEC.
           PERFORM SHOW.
           EXEC SQL DECLARE D01-R CURSOR FOR SELECT B FROM CBL_D01
             ORDER BY K, ROWID END-EXEC.
           EXEC SQL OPEN D01-R END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH D01-R INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE D01-R END-EXEC.
           EXEC SQL DROP TABLE CBL_D01 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
