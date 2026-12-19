       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAFVAR.
      * Pro*COBOL with a database: FETCH into host variables which
      * EXEC SQL VAR gives the external datatype DISPLAY (G 4-34 to
      * 4-38), as Sample Program 2 of the guide has them, and FETCH
      * into host tables, which gets as many rows as they have, the
      * last batch with NOT FOUND and SQLERRD(3) counting all rows so
      * far (G 7-4 to 7-7), as Sample Programs 3 and 14 have them. The
      * same with the answers of fetchvar.toml.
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
       01 EMPNO PIC S9(4) COMP.
       01 ENAME PIC X(10).
       01 SALARY PIC S9(6)V99 DISPLAY SIGN LEADING SEPARATE.
       01 EMP-TABLES.
          05 T-EMPNO OCCURS 2 TIMES PIC S9(4) COMP.
          05 T-ENAME OCCURS 2 TIMES PIC X(10).
          05 T-SALARY OCCURS 2 TIMES PIC S9(6)V99
                      DISPLAY SIGN LEADING SEPARATE.
           EXEC SQL VAR SALARY IS DISPLAY(8,2) END-EXEC.
           EXEC SQL VAR T-SALARY IS DISPLAY(8,2) END-EXEC.
       01 I PIC S9(4) COMP.
       01 DONE-SO-FAR PIC S9(9) COMP VALUE 0.
       01 IN-BATCH PIC S9(9) COMP.
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-SAL PIC -(5)9.99.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_FV';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_FV (EMPNO NUMBER(4),
             ENAME VARCHAR2(10), SAL NUMBER(7, 2)) END-EXEC.
           PERFORM SHOW-CODE.
      * A host variable of DISPLAY sends its number too.
           MOVE 7369 TO EMPNO. MOVE "SMITH" TO ENAME.
           MOVE 800.5 TO SALARY.
           EXEC SQL INSERT INTO CBL_FV VALUES (:EMPNO, :ENAME, :SALARY)
           END-EXEC.
           MOVE 7499 TO EMPNO. MOVE "ALLEN" TO ENAME.
           MOVE 1600 TO SALARY.
           EXEC SQL INSERT INTO CBL_FV VALUES (:EMPNO, :ENAME, :SALARY)
           END-EXEC.
           MOVE 7521 TO EMPNO. MOVE "WARD" TO ENAME.
           MOVE -1250.25 TO SALARY.
           EXEC SQL INSERT INTO CBL_FV VALUES (:EMPNO, :ENAME, :SALARY)
           END-EXEC.
           PERFORM SHOW-CODE.
      * One row at a time, into DISPLAY.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT ENAME, SAL
             FROM CBL_FV ORDER BY EMPNO END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           PERFORM UNTIL SQLCODE NOT = 0
             EXEC SQL FETCH C1 INTO :ENAME, :SALARY END-EXEC
             IF SQLCODE = 0
               MOVE SALARY TO SHOWN-SAL
               DISPLAY "ROW " ENAME SHOWN-SAL " " SALARY
             END-IF
             PERFORM SHOW-CODE
           END-PERFORM.
           EXEC SQL CLOSE C1 END-EXEC.
      * Two rows at a time, into tables.
           EXEC SQL DECLARE C2 CURSOR FOR SELECT EMPNO, ENAME, SAL
             FROM CBL_FV ORDER BY EMPNO END-EXEC.
           EXEC SQL OPEN C2 END-EXEC.
           PERFORM UNTIL SQLCODE NOT = 0
             EXEC SQL FETCH C2 INTO :T-EMPNO, :T-ENAME, :T-SALARY
             END-EXEC
             COMPUTE IN-BATCH = SQLERRD(3) - DONE-SO-FAR
             MOVE SQLERRD(3) TO DONE-SO-FAR
             PERFORM VARYING I FROM 1 BY 1 UNTIL I > IN-BATCH
               MOVE T-EMPNO(I) TO SHOWN-N
               MOVE T-SALARY(I) TO SHOWN-SAL
               DISPLAY "BATCH" SHOWN-N " " T-ENAME(I) SHOWN-SAL
             END-PERFORM
             PERFORM SHOW-CODE
           END-PERFORM.
           EXEC SQL CLOSE C2 END-EXEC.
           EXEC SQL DROP TABLE CBL_FV END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
