       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACALLDEMO.
      * Pro*COBOL with a database: host tables as the PL/SQL tables of
      * a stored procedure, IN, IN OUT and OUT, as Sample Program 9
      * does with CALLDEMO.GET_EMPLOYEES (Pro*COBOL Programmer's Guide
      * 10.2, 6-10 to 6-12, 6-18 to 6-21), with PICX=VARCHAR2 as it
      * says. The same with the answers of calldemo.toml.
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
       01 DEPT-NUM PIC S9(9) COMP.
       01 EMP-TABLES.
          05 EMP-NAME OCCURS 3 TIMES PIC X(10).
          05 SALARY OCCURS 3 TIMES PIC S9(5)V99 COMP-3.
       01 DONE-FLAG PIC S9(9) COMP.
       01 TABLE-SIZE PIC S9(9) COMP VALUE 3.
       01 NUM-RET PIC S9(9) COMP.
       01 COUNTER PIC S9(9) COMP.
       01 TOTAL PIC S9(9) COMP.
       01 SHOWN-SAL PIC -(5)9.99.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_CD';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_CD (ENAME VARCHAR2(10),
             SAL NUMBER(7, 2), DEPTNO NUMBER(2)) END-EXEC.
           EXEC SQL INSERT INTO CBL_CD VALUES ('SMITH', 800, 20)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CD VALUES ('JONES', 2975, 20)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CD VALUES ('SCOTT', 3000, 20)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CD VALUES ('ADAMS', 1100, 20)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CD VALUES ('KING', 5000, 10)
           END-EXEC.
           EXEC SQL COMMIT END-EXEC.
      * The package of Sample Program 9, made by dynamic SQL, as the
      * precompiler takes no CREATE PACKAGE BODY; := is CHR(58) and
      * CHR(61), as a colon in the text would be a host variable.
           EXEC SQL EXECUTE
             DECLARE
               B VARCHAR2(2000);
               A VARCHAR2(3);
             BEGIN
               A := CHR(58) || CHR(61);
               EXECUTE IMMEDIATE
                 'CREATE OR REPLACE PACKAGE CBL_CALLDEMO'
                 || ' AS TYPE NAME_ARRAY IS TABLE OF CBL_CD.ENAME%TYPE'
                 || ' INDEX BY BINARY_INTEGER;'
                 || ' TYPE SAL_ARRAY IS TABLE OF CBL_CD.SAL%TYPE'
                 || ' INDEX BY BINARY_INTEGER;'
                 || ' PROCEDURE GET_EMPLOYEES(DEPT_NUMBER IN NUMBER,'
                 || ' BATCH_SIZE IN INTEGER, FOUND IN OUT INTEGER,'
                 || ' DONE_FETCH OUT INTEGER, EMP_NAME OUT NAME_ARRAY,'
                 || ' SAL OUT SAL_ARRAY);'
                 || ' PROCEDURE RAISE(SAL IN OUT SAL_ARRAY);'
                 || ' PROCEDURE TOTAL(SAL IN SAL_ARRAY, T OUT NUMBER);'
                 || ' END;';
               B := 'CREATE OR REPLACE PACKAGE BODY CBL_CALLDEMO AS'
                 || ' CURSOR GET_EMP(DEPT_NUMBER IN NUMBER) IS'
                 || ' SELECT ENAME, SAL FROM CBL_CD'
                 || ' WHERE DEPTNO = DEPT_NUMBER ORDER BY ENAME;'
                 || ' PROCEDURE GET_EMPLOYEES(DEPT_NUMBER IN NUMBER,'
                 || ' BATCH_SIZE IN INTEGER, FOUND IN OUT INTEGER,'
                 || ' DONE_FETCH OUT INTEGER, EMP_NAME OUT NAME_ARRAY,'
                 || ' SAL OUT SAL_ARRAY) IS BEGIN'
                 || ' IF NOT GET_EMP%ISOPEN THEN'
                 || ' OPEN GET_EMP(DEPT_NUMBER);'
                 || ' END IF; DONE_FETCH ' || A || ' 0; FOUND ' || A
                 || ' 0; FOR I IN 1..BATCH_SIZE LOOP'
                 || ' FETCH GET_EMP INTO EMP_NAME(I), SAL(I);'
                 || ' IF GET_EMP%NOTFOUND THEN CLOSE GET_EMP;'
                 || ' DONE_FETCH ' || A || ' 1; EXIT; ELSE FOUND '
                 || A || ' FOUND + 1; END IF; END LOOP; END;'
                 || ' PROCEDURE RAISE(SAL IN OUT SAL_ARRAY) IS BEGIN'
                 || ' SAL(2) ' || A || ' SAL(2) * 2; END;'
                 || ' PROCEDURE TOTAL(SAL IN SAL_ARRAY,'
                 || ' T OUT NUMBER) IS'
                 || ' BEGIN T ' || A || ' 0; FOR I IN 1..SAL.COUNT LOOP'
                 || ' T ' || A || ' T + SAL(I); END LOOP; END; END;';
               EXECUTE IMMEDIATE B;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
      * As Sample Program 9 does (INIT-TABLES).
           PERFORM VARYING COUNTER FROM 1 BY 1 UNTIL COUNTER > 3
             MOVE SPACE TO EMP-NAME(COUNTER)
             MOVE ZERO TO SALARY(COUNTER)
           END-PERFORM.
      * Batches of 3: the OUT tables have as many rows as were found,
      * and the elements after them keep what they had.
           MOVE 20 TO DEPT-NUM.
           MOVE ZERO TO DONE-FLAG.
           MOVE ZERO TO NUM-RET.
           PERFORM FETCH-BATCH UNTIL DONE-FLAG = 1.
      * A NUMBER table IN OUT: the procedure changes the second row.
           MOVE 100 TO SALARY(1). MOVE 200 TO SALARY(2).
           MOVE 300 TO SALARY(3).
           EXEC SQL EXECUTE
             BEGIN CBL_CALLDEMO.RAISE(:SALARY); END;
           END-EXEC.
           PERFORM VARYING COUNTER FROM 1 BY 1 UNTIL COUNTER > 3
             MOVE SALARY(COUNTER) TO SHOWN-SAL
             DISPLAY "RAISED" SHOWN-SAL
           END-PERFORM.
      * IN: the whole table goes to the procedure.
           EXEC SQL EXECUTE
             BEGIN CBL_CALLDEMO.TOTAL(:SALARY, :TOTAL); END;
           END-EXEC.
           MOVE TOTAL TO SHOWN-N.
           DISPLAY "TOTAL" SHOWN-N.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP PACKAGE CBL_CALLDEMO';
             END;
           END-EXEC.
           EXEC SQL DROP TABLE CBL_CD END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       FETCH-BATCH.
           EXEC SQL EXECUTE
             BEGIN
               CBL_CALLDEMO.GET_EMPLOYEES
                 (:DEPT-NUM, :TABLE-SIZE, :NUM-RET, :DONE-FLAG,
                  :EMP-NAME, :SALARY);
             END;
           END-EXEC.
           IF SQLCODE NOT = 0
             PERFORM SHOW-CODE
             MOVE 1 TO DONE-FLAG
           END-IF.
           MOVE NUM-RET TO SHOWN-N.
           DISPLAY "BATCH" SHOWN-N " DONE " DONE-FLAG.
           PERFORM VARYING COUNTER FROM 1 BY 1 UNTIL COUNTER > 3
             MOVE SALARY(COUNTER) TO SHOWN-SAL
             DISPLAY "  " EMP-NAME(COUNTER) SHOWN-SAL
           END-PERFORM.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
