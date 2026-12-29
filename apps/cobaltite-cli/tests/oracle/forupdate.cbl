       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAFORUP.
      * Pro*COBOL with a database: cursors FOR UPDATE, UPDATE and
      * DELETE of the row which a cursor fetched last with CURRENT OF,
      * a cursor of CURRENT OF without FOR UPDATE, which Pro*COBOL adds
      * (G 3-16, 5-12), and FETCH after COMMIT, which closes a cursor
      * FOR UPDATE (3-16). The same with the answers of forupdate.toml.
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
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 EMPNO PIC S9(4).
       01 SAL PIC S9(5)V99.
       01 N PIC S9(9).
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-SAL PIC -(5)9.99.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_FU';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_FU (EMPNO NUMBER(4),
             SAL NUMBER(7, 2)) END-EXEC.
           EXEC SQL INSERT INTO CBL_FU VALUES (7369, 800) END-EXEC.
           EXEC SQL INSERT INTO CBL_FU VALUES (7499, 1600) END-EXEC.
           EXEC SQL INSERT INTO CBL_FU VALUES (7521, 1250) END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT EMPNO, SAL FROM CBL_FU
             ORDER BY EMPNO FOR UPDATE OF SAL END-EXEC.
           EXEC SQL DECLARE C2 CURSOR FOR SELECT EMPNO FROM CBL_FU
             WHERE EMPNO = 7521 END-EXEC.
           EXEC SQL DECLARE C3 CURSOR FOR SELECT EMPNO FROM CBL_FU
             ORDER BY EMPNO FOR UPDATE END-EXEC.
      * UPDATE and DELETE of the row which C1 fetched last.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :EMPNO, :SAL END-EXEC.
           EXEC SQL UPDATE CBL_FU SET SAL = SAL + 100
             WHERE CURRENT OF C1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL FETCH C1 INTO :EMPNO, :SAL END-EXEC.
           EXEC SQL DELETE FROM CBL_FU WHERE CURRENT OF C1 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE C1 END-EXEC.
      * C2 has no FOR UPDATE, but CURRENT OF.
           EXEC SQL OPEN C2 END-EXEC.
           EXEC SQL FETCH C2 INTO :EMPNO END-EXEC.
           EXEC SQL UPDATE CBL_FU SET SAL = 0 WHERE CURRENT OF C2
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE C2 END-EXEC.
      * CURRENT OF a cursor which is not open, and of one which has
      * fetched no row: an error, and no row is changed (G 5-12).
           EXEC SQL UPDATE CBL_FU SET SAL = 1 WHERE CURRENT OF C2
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL OPEN C2 END-EXEC.
           EXEC SQL DELETE FROM CBL_FU WHERE CURRENT OF C2 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CLOSE C2 END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL SELECT COUNT(*), SUM(SAL) INTO :N, :SAL FROM CBL_FU
           END-EXEC.
           MOVE N TO SHOWN-N.
           MOVE SAL TO SHOWN-SAL.
           DISPLAY "COUNT" SHOWN-N " SUM" SHOWN-SAL.
      * COMMIT closes a cursor FOR UPDATE: a FETCH after it is out of
      * sequence.
           EXEC SQL OPEN C3 END-EXEC.
           EXEC SQL FETCH C3 INTO :EMPNO END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL FETCH C3 INTO :EMPNO END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP TABLE CBL_FU END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
      * After an error SQLERRD(3) is undefined (G 10.2, 8-9).
           IF SQLCODE < 0
             DISPLAY "SQLCODE" SHOWN-N
           ELSE
             DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3)
           END-IF.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
