       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACURVAR.
      * Pro*COBOL with a database: a cursor variable, which a stored
      * procedure opens as Sample Program 11 does with EMP_DEMO_PKG,
      * and then a block itself (Pro*COBOL Programmer's Guide 10.2,
      * 6-23 to 6-27). FETCH gets its rows one at a time, with NOT
      * FOUND after the last and SQLERRD(3) counting them, and into a
      * host table as many as it has (7-6). The same with the answers
      * of curvar.toml.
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
       01 EMP-CUR SQL-CURSOR.
       01 EMP-DEP PIC S9(4) COMP.
       01 EMP-NAM PIC X(10).
       01 EMP-SAL PIC S9(6)V99 DISPLAY SIGN LEADING SEPARATE.
       01 EMP-SAL-IND PIC S9(4) COMP.
       01 NAMES.
          05 NAME-OF OCCURS 2 TIMES PIC X(6).
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-SAL PIC -(5)9.99.
       01 SHOWN-IND PIC -(4)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_CV';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_CV (ENAME VARCHAR2(10),
             SAL NUMBER(7, 2), DEPTNO NUMBER(2)) END-EXEC.
           EXEC SQL INSERT INTO CBL_CV VALUES ('WARD', 1250, 30)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CV VALUES ('ALLEN', 1600, 30)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CV VALUES ('JAMES', NULL, 30)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CV VALUES ('SMITH', 800, 20)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CV VALUES ('ADAMS', 1100, 20)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_CV VALUES ('SCOTT', 3000, 20)
           END-EXEC.
           EXEC SQL COMMIT END-EXEC.
      * The package of Sample Program 11, made by dynamic SQL, as the
      * precompiler takes no CREATE PACKAGE BODY.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE
                 'CREATE OR REPLACE PACKAGE CBL_CV_PKG AS'
                 || ' TYPE EMP_CUR_TYPE IS REF CURSOR;'
                 || ' PROCEDURE OPEN_CUR(CURS IN OUT EMP_CUR_TYPE,'
                 || ' DEPT_NUM IN NUMBER);'
                 || ' END;';
               EXECUTE IMMEDIATE
                 'CREATE OR REPLACE PACKAGE BODY CBL_CV_PKG AS'
                 || ' PROCEDURE OPEN_CUR(CURS IN OUT EMP_CUR_TYPE,'
                 || ' DEPT_NUM IN NUMBER) IS BEGIN'
                 || ' OPEN CURS FOR SELECT ENAME, SAL FROM CBL_CV'
                 || ' WHERE DEPTNO = DEPT_NUM ORDER BY ENAME;'
                 || ' END; END;';
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ALLOCATE :EMP-CUR END-EXEC.
      * Opened by the stored procedure, as Sample Program 11 does.
           MOVE 30 TO EMP-DEP.
           EXEC SQL EXECUTE
             BEGIN
               CBL_CV_PKG.OPEN_CUR(:EMP-CUR, :EMP-DEP);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM FETCH-ONE 4 TIMES.
           EXEC SQL CLOSE :EMP-CUR END-EXEC.
           PERFORM SHOW-CODE.
      * Opened by the block itself, and fetched into a host table.
           MOVE 20 TO EMP-DEP.
           EXEC SQL EXECUTE
             BEGIN
               OPEN :EMP-CUR FOR SELECT ENAME FROM CBL_CV
                 WHERE DEPTNO = :EMP-DEP ORDER BY ENAME;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM FETCH-TABLE 2 TIMES.
           EXEC SQL CLOSE :EMP-CUR END-EXEC.
           EXEC SQL FREE :EMP-CUR END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP PACKAGE CBL_CV_PKG';
             END;
           END-EXEC.
           EXEC SQL DROP TABLE CBL_CV END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       FETCH-ONE.
           MOVE SPACES TO EMP-NAM.
           MOVE ZERO TO EMP-SAL.
           EXEC SQL FETCH :EMP-CUR INTO :EMP-NAM, :EMP-SAL:EMP-SAL-IND
           END-EXEC.
           MOVE EMP-SAL TO SHOWN-SAL.
           MOVE EMP-SAL-IND TO SHOWN-IND.
           MOVE SQLERRD(3) TO SHOWN-N.
           DISPLAY "ROW " EMP-NAM SHOWN-SAL SHOWN-IND SHOWN-N.
           PERFORM SHOW-CODE.
       FETCH-TABLE.
           MOVE SPACES TO NAMES.
           EXEC SQL FETCH :EMP-CUR INTO :NAME-OF END-EXEC.
           MOVE SQLERRD(3) TO SHOWN-N.
           DISPLAY "ROWS " NAME-OF(1) NAME-OF(2) SHOWN-N.
           PERFORM SHOW-CODE.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
