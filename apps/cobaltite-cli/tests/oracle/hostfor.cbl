       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTFOR.
      * Pro*COBOL with a database: FOR with EXECUTE, with a literal,
      * with single items, and above the smallest table (10.2 7-12,
      * 7-13, E-24, E-30, E-41, E-42, E-65). Rows of design/cases/
      * procobol-host-variables.tsv.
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
       01 CTL.
          05 M PIC S9(4) COMP VALUE 2.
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
             'DROP TABLE CBL_HF'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_HF (K NUMBER, V VARCHAR2(10))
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
             CBL_HF ORDER BY K, V END-EXEC.
      * EXECUTE: the host variable of FOR is no place-holder (E-30)
           MOVE 'INSERT INTO CBL_HF VALUES (:N, :B)'
             TO Q.
           EXEC SQL PREPARE S1 FROM :Q
             END-EXEC.
           EXEC SQL FOR :N EXECUTE S1 USING :TK, :TV
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR 1 EXECUTE S1 USING :TK, :TV:TVI
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * a prepared block, once for each element (7-12)
           MOVE 'BEGIN INSERT INTO CBL_HF VALUES (:A, :B); END;'
             TO Q.
           EXEC SQL PREPARE S1 FROM :Q
             END-EXEC.
           EXEC SQL FOR :N EXECUTE S1 USING :TK, :TV
             END-EXEC.
           PERFORM ALL-ROWS.
      * OPEN which executes (E-52)
           MOVE 'INSERT INTO CBL_HF VALUES (:A, :B)'
             TO Q.
           EXEC SQL PREPARE S1 FROM :Q
             END-EXEC.
           EXEC SQL DECLARE CO CURSOR FOR S1
             END-EXEC.
           EXEC SQL FOR :N OPEN CO USING :TK, :TV
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * above the smallest table the table counts (E-24, E-41, E-42)
           MOVE 4 TO N.
           EXEC SQL FOR :N INSERT INTO CBL_HF VALUES (:TK, :TV)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :N UPDATE CBL_HF SET V = 'x' WHERE K = :TK
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :N EXECUTE S1 USING :TK, :TV
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :N DELETE FROM CBL_HF WHERE K = :TK AND V = :TV
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * a literal (E-41), and a number above the table
           EXEC SQL FOR 2 INSERT INTO CBL_HF VALUES (:TK, :TV)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR 40000 INSERT INTO CBL_HF VALUES (:TK, :TV)
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * the item of FOR qualified by its group, also on two lines
           EXEC SQL FOR :CTL.M INSERT INTO CBL_HF VALUES (:TK, :TV)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :CTL.
             M UPDATE CBL_HF SET V = 'q' WHERE K = :TK END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
           EXEC SQL FOR :CTL.M EXECUTE S1 USING :TK, :TV
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :CTL.M DELETE FROM CBL_HF WHERE K = :TK
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :CTL.M INSERT INTO CBL_HF VALUES (:K, :V)
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
      * single items: executed once, whatever FOR is (E-41)
           MOVE 2 TO N. MOVE 5 TO K.
           EXEC SQL FOR :N INSERT INTO CBL_HF VALUES (:K, :V)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :N INSERT INTO CBL_HF VALUES (:GRP)
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :N UPDATE CBL_HF SET V = 'ww' WHERE K = :K
             END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :N DELETE FROM CBL_HF WHERE K = :K AND V = :V
             END-EXEC.
           PERFORM SHOW.
      * with RETURNING, of a row and of none, which leaves the item
           EXEC SQL FOR :N UPDATE CBL_HF SET V = 'rr' WHERE K = :K
             RETURNING K + 1 INTO :K END-EXEC.
           PERFORM SHOW.
           EXEC SQL FOR :N UPDATE CBL_HF SET V = 'no' WHERE K = :K
             RETURNING K + 1 INTO :K END-EXEC.
           PERFORM SHOW.
           MOVE K TO R-ED. DISPLAY "K " R-ED.
           PERFORM ALL-ROWS.
      * FOR of 0: no row, and the next statement (8.0.5 10-12)
           MOVE 0 TO N.
           EXEC SQL FOR :N INSERT INTO CBL_HF VALUES (:TK, :TV)
             END-EXEC.
           MOVE 1 TO N.
           EXEC SQL FOR :N INSERT INTO CBL_HF VALUES (:TK, :TV)
             END-EXEC.
           PERFORM SHOW.
           PERFORM ALL-ROWS.
           EXEC SQL DROP TABLE CBL_HF END-EXEC.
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
           EXEC SQL DELETE FROM CBL_HF END-EXEC.
