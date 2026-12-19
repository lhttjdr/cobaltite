       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORANONEA.
      * Pro*COBOL with a database: UPDATE and DELETE of no rows are
      * NOT FOUND (G 8-7, 8-15), static and dynamic; with
      * MODE=ANSI, where INSERT of no rows is +100
      * (8-7). The same with the answers of nothing-ansi.toml.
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
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 N PIC S9(9).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_NO';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_NO (N NUMBER(4)) END-EXEC.
           EXEC SQL INSERT INTO CBL_NO VALUES (1) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL UPDATE CBL_NO SET N = 2 WHERE N = 9 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DELETE FROM CBL_NO WHERE N = 9 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL INSERT INTO CBL_NO SELECT N FROM CBL_NO
             WHERE N = 9 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE IMMEDIATE
             'DELETE FROM CBL_NO WHERE N = 8' END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL UPDATE CBL_NO SET N = 3 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP TABLE CBL_NO END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
