       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORARETRN.
      * Pro*COBOL with a database: INSERT, UPDATE and DELETE with
      * RETURNING or RETURN ... INTO (G 5-7, E-24, E-42, E-65), with
      * an indicator which gets -1 for NULL, an UPDATE without WHERE,
      * and UPDATE of no rows, which is NOT FOUND
      * and leaves the host variables (8-7). The same with the answers
      * of returning.toml.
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
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 EMPNO PIC 9(4).
       01 ENAME PIC X(10).
       01 SAL PIC S9(5)V99.
       01 COMM PIC S9(5)V99.
       01 COMM-I PIC S9(4) COMP.
       01 N PIC S9(9).
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-SAL PIC -(5)9.99.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_RT';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_RT (EMPNO NUMBER(4),
             ENAME VARCHAR2(10), SAL NUMBER(7, 2), COMM NUMBER(7, 2))
           END-EXEC.
           EXEC SQL INSERT INTO CBL_RT VALUES (7369, 'SMITH', 800,
             NULL) RETURNING EMPNO, ENAME, SAL * 2
             INTO :EMPNO, :ENAME, :SAL END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SAL TO SHOWN-SAL.
           DISPLAY "INSERTED " EMPNO " " ENAME SHOWN-SAL.
           MOVE 5 TO COMM-I.
           EXEC SQL UPDATE CBL_RT SET SAL = SAL + 100
             WHERE EMPNO = 7369 RETURN SAL, COMM
             INTO :SAL, :COMM:COMM-I END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SAL TO SHOWN-SAL.
           MOVE COMM-I TO SHOWN-N.
           DISPLAY "UPDATED" SHOWN-SAL SHOWN-N.
           EXEC SQL UPDATE CBL_RT SET SAL = SAL + 1
             WHERE EMPNO = 9999 RETURNING SAL INTO :SAL END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SAL TO SHOWN-SAL.
           DISPLAY "LEFT" SHOWN-SAL.
           EXEC SQL UPDATE CBL_RT SET COMM = 50 RETURN COMM + SAL
             INTO :COMM END-EXEC.
           PERFORM SHOW-CODE.
           MOVE COMM TO SHOWN-SAL.
           DISPLAY "ALL" SHOWN-SAL.
           EXEC SQL DELETE FROM CBL_RT WHERE EMPNO = 7369
             RETURNING ENAME INTO :ENAME END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "DELETED " ENAME.
           EXEC SQL DROP TABLE CBL_RT END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
