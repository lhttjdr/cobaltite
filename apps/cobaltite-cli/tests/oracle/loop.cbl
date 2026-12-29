       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOOP.
      * Pro*COBOL with a database: CONNECT, SELECT INTO, cursors, the
      * rows which FETCH gets one by one, INSERT, UPDATE and DELETE,
      * COMMIT and ROLLBACK, a block of PL/SQL, dynamic SQL, and the
      * SQLCA. The same with the answers of loop.toml.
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
       01 ENAME PIC X(10).
       01 SAL PIC S9(5)V99.
       01 COMM PIC S9(5)V99.
       01 COMM-IND PIC S9(4) COMP.
       01 N PIC S9(9).
       01 STMT PIC X(80).
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-SAL PIC -(5)9.99.
       01 SHOWN-IND PIC -9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_EMP';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP SEQUENCE CBL_SEQ';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_EMP (EMPNO NUMBER(4)
             CONSTRAINT CBL_EMP_PK PRIMARY KEY, ENAME VARCHAR2(10),
             SAL NUMBER(7, 2), COMM NUMBER(7, 2)) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CREATE SEQUENCE CBL_SEQ END-EXEC.
      * INSERT: SQLERRD(3) is 1 for each.
           MOVE 7369 TO EMPNO. MOVE "SMITH" TO ENAME.
           MOVE 800 TO SAL. MOVE -1 TO COMM-IND.
           EXEC SQL INSERT INTO CBL_EMP VALUES (:EMPNO, :ENAME, :SAL,
             :COMM:COMM-IND) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 7499 TO EMPNO. MOVE "ALLEN" TO ENAME.
           MOVE 1600 TO SAL. MOVE 300 TO COMM. MOVE 0 TO COMM-IND.
           EXEC SQL INSERT INTO CBL_EMP VALUES (:EMPNO, :ENAME, :SAL,
             :COMM:COMM-IND) END-EXEC.
           MOVE 7521 TO EMPNO. MOVE "WARD" TO ENAME.
           MOVE 1250 TO SAL. MOVE 500 TO COMM.
           EXEC SQL INSERT INTO CBL_EMP VALUES (:EMPNO, :ENAME, :SAL,
             :COMM:COMM-IND) END-EXEC.
           PERFORM SHOW-CODE.
      * The same key again: ORA-00001.
           EXEC SQL INSERT INTO CBL_EMP (EMPNO) VALUES (:EMPNO)
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL COMMIT END-EXEC.
      * UPDATE of two rows.
           MOVE 1500 TO SAL.
           EXEC SQL UPDATE CBL_EMP SET SAL = SAL + 100
             WHERE SAL < :SAL END-EXEC.
           PERFORM SHOW-CODE.
      * SELECT INTO, with a NULL in an indicator.
           MOVE 7369 TO EMPNO.
           EXEC SQL SELECT ENAME, SAL, COMM INTO :ENAME, :SAL,
             :COMM:COMM-IND FROM CBL_EMP WHERE EMPNO = :EMPNO END-EXEC.
           MOVE SAL TO SHOWN-SAL.
           MOVE COMM-IND TO SHOWN-IND.
           DISPLAY "SELECTED " ENAME SHOWN-SAL " " SHOWN-IND.
           PERFORM SHOW-CODE.
      * No row, and too many.
           MOVE 1 TO EMPNO.
           EXEC SQL SELECT ENAME INTO :ENAME FROM CBL_EMP
             WHERE EMPNO = :EMPNO END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT ENAME INTO :ENAME FROM CBL_EMP END-EXEC.
           PERFORM SHOW-CODE.
      * A cursor: SQLERRD(3) counts the rows which were fetched.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT EMPNO, ENAME, SAL
             FROM CBL_EMP ORDER BY EMPNO END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           PERFORM UNTIL SQLCODE NOT = 0
             EXEC SQL FETCH C1 INTO :EMPNO, :ENAME, :SAL END-EXEC
             IF SQLCODE = 0
               MOVE SAL TO SHOWN-SAL
               MOVE EMPNO TO SHOWN-N
               DISPLAY "ROW" SHOWN-N " " ENAME SHOWN-SAL
             END-IF
             PERFORM SHOW-CODE
           END-PERFORM.
           EXEC SQL CLOSE C1 END-EXEC.
      * The error of the second row comes with the second FETCH.
           EXEC SQL DECLARE C2 CURSOR FOR SELECT CASE WHEN EMPNO = 7499
             THEN 1 / 0 ELSE EMPNO END FROM CBL_EMP ORDER BY EMPNO
           END-EXEC.
           EXEC SQL OPEN C2 END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM 2 TIMES
             EXEC SQL FETCH C2 INTO :N END-EXEC
             PERFORM SHOW-CODE
           END-PERFORM.
           EXEC SQL CLOSE C2 END-EXEC.
      * NEXTVAL is only for the rows which are fetched: the first by
      * OPEN, and two by the second FETCH, by PREFETCH=1, the default.
           EXEC SQL DECLARE C3 CURSOR FOR SELECT CBL_SEQ.NEXTVAL
             FROM CBL_EMP END-EXEC.
           EXEC SQL OPEN C3 END-EXEC.
           PERFORM 2 TIMES
             EXEC SQL FETCH C3 INTO :N END-EXEC
           END-PERFORM.
           EXEC SQL CLOSE C3 END-EXEC.
           EXEC SQL SELECT CBL_SEQ.NEXTVAL INTO :N FROM DUAL END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "NEXTVAL" SHOWN-N.
      * A block of PL/SQL gives back its host variables.
           MOVE 0 TO SAL.
           EXEC SQL EXECUTE
             BEGIN
               FOR R IN (SELECT SAL FROM CBL_EMP) LOOP
                 :SAL := :SAL + R.SAL;
               END LOOP;
             END;
           END-EXEC.
           MOVE SAL TO SHOWN-SAL.
           DISPLAY "TOTAL" SHOWN-SAL.
           PERFORM SHOW-CODE.
      * ROLLBACK takes back what was not committed.
           EXEC SQL DELETE FROM CBL_EMP END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_EMP END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "COUNT" SHOWN-N.
      * Dynamic SQL, method 2.
           MOVE "DELETE FROM CBL_EMP WHERE EMPNO > :X" TO STMT.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           MOVE 7400 TO EMPNO.
           EXEC SQL EXECUTE S1 USING :EMPNO END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL DROP TABLE CBL_EMP END-EXEC.
           EXEC SQL DROP SEQUENCE CBL_SEQ END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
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
