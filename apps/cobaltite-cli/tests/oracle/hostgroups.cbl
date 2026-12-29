       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTGROUPS.
      * Pro*COBOL with a database: groups in VALUES of INSERT, with
      * indicators, tables and FOR (10.2 4-17, 4-20, 7-15, E-41). Rows
      * of design/cases/procobol-host-variables.tsv.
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
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 R-ED PIC -(6)9.
       01 ROW-TEXT PIC X(12).
       01 ROW-IND PIC S9(4) COMP.
       01 N PIC S9(4) COMP.
       01 K PIC S9(4) COMP VALUE 5.
       01 I PIC S9(4) COMP VALUE -1.
       01 V PIC X(2) VALUE "vv".
       01 Q PIC X(72).
       01 G1.
          05 G1-K PIC S9(4) COMP VALUE 9.
       01 GRP.
          05 GK PIC S9(4) COMP VALUE 1.
          05 GV PIC X(2) VALUE "ab".
       01 GRI.
          05 GKI PIC S9(4) COMP VALUE 0.
          05 GVI PIC S9(4) COMP VALUE -1.
       01 TBS.
          05 TK PIC S9(4) COMP OCCURS 3.
          05 TV PIC X(2) OCCURS 3.
       01 TBI.
          05 TKI PIC S9(4) COMP OCCURS 3.
          05 TVI PIC S9(4) COMP OCCURS 3.
       01 TGS.
          05 TGE OCCURS 3.
             10 TGK PIC S9(4) COMP.
             10 TGV PIC X(2).
       01 TGIS.
          05 TGI OCCURS 3.
             10 TGKI PIC S9(4) COMP.
             10 TGVI PIC S9(4) COMP.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_HG'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_HG (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3
             MOVE N TO TK(N) TGK(N)
             MOVE 0 TO TKI(N) TVI(N) TGKI(N) TGVI(N)
           END-PERFORM.
           MOVE "aa" TO TV(1) TGV(1).
           MOVE "bb" TO TV(2) TGV(2).
           MOVE "cc" TO TV(3) TGV(3).
           MOVE -1 TO TVI(2) TGVI(2).
           MOVE 2 TO N.
           EXEC SQL DECLARE CR CURSOR FOR SELECT K||' ['||V||']' FROM
             CBL_HG ORDER BY K, V END-EXEC.
           EXEC SQL DECLARE CS CURSOR FOR SELECT V FROM CBL_HG
             WHERE K = :GRP.
             GK END-EXEC.
      * a group, with the columns and without them, beside others (4-17)
           EXEC SQL INSERT INTO CBL_HG VALUES (:GRP)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_HG (V, K)
             VALUES (:GV, :GRP.GK + 1)
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * the text of a host variable in a literal stays
           EXEC SQL INSERT INTO CBL_HG VALUES (:K, ':GRP')
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * too few and too many items: the errors of the database (5-7)
           EXEC SQL INSERT INTO CBL_HG (K) VALUES (:GRP)
             END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY C-ED.
           EXEC SQL INSERT INTO CBL_HG VALUES (:G1)
             END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY C-ED.
           PERFORM ALL-ROWS.
      * a group of indicators, a blank before it (4-19, 4-20)
           EXEC SQL INSERT INTO CBL_HG VALUES (:GRP:GRI)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_HG VALUES (:GRP :GRI)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_HG VALUES (:GRP INDICATOR :GRI)
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * a table of groups with its indicators (7-15)
           EXEC SQL INSERT INTO CBL_HG VALUES (:TGE:TGI)
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * a group with tables, and FOR (4-17, 7-4, E-41)
           EXEC SQL INSERT INTO CBL_HG VALUES (:TBS:TBI)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :N INSERT INTO CBL_HG 
             VALUES (:TGE)
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * with RETURNING into an item (5-7)
           EXEC SQL INSERT INTO CBL_HG VALUES (:GRP)
             RETURNING K + 6 INTO :K
             END-EXEC.
           PERFORM SHOW.
           MOVE K TO R-ED. DISPLAY R-ED.
           PERFORM ALL-ROWS.
      * one host variable twice, once with an indicator (4-19)
           EXEC SQL INSERT INTO CBL_HG VALUES (1, :V:I)
             END-EXEC.
           EXEC SQL INSERT INTO CBL_HG SELECT 2, :V || NVL(:V:I, 'n')
             FROM DUAL
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
           EXEC SQL INSERT INTO CBL_HG VALUES (1, 'x') END-EXEC.
           EXEC SQL UPDATE CBL_HG SET K = :K:I, V = :K END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * a name on two lines, and the colon of JSON_OBJECT (7-3)
           EXEC SQL INSERT INTO CBL_HG VALUES (:GRP.
             GK, 'z') END-EXEC.
           PERFORM SHOW.
      * and in the query of a cursor, which OPEN sends (5-10)
           EXEC SQL OPEN CS END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY C-ED.
           EXEC SQL FETCH CS INTO :V END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY C-ED " " V.
           EXEC SQL CLOSE CS END-EXEC.
           EXEC SQL INSERT INTO CBL_HG
             SELECT 4, SUBSTR(JSON_OBJECT('i' : UPPER('x')), 2, 7)
             FROM DUAL END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
           EXEC SQL DROP TABLE CBL_HG END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           DISPLAY "# " C-ED " " R-ED.
      * The rows of the table, which is empty then.
       ALL-ROWS.
           EXEC SQL OPEN CR END-EXEC.
           MOVE 0 TO SQLCODE.
           PERFORM UNTIL SQLCODE NOT = 0
             MOVE SPACES TO ROW-TEXT
             EXEC SQL FETCH CR INTO :ROW-TEXT:ROW-IND END-EXEC
             IF SQLCODE = 0 DISPLAY "db: " ROW-TEXT END-IF
           END-PERFORM.
           EXEC SQL CLOSE CR END-EXEC.
           EXEC SQL DELETE FROM CBL_HG END-EXEC.
