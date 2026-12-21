       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORASTORED.
      * Pro*COBOL with a database: stored procedures, functions and
      * packages, which Oracle Database keeps, and the interpreter of
      * PL/SQL: with stored.toml, plsql = "interpreter" without the
      * database, and with the database and plsql = "interpreter"
      * (stored.interpreter). The same comes out each way.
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
       01 N PIC S9(4).
       01 M PIC S9(4).
       01 R PIC S9(4).
       01 STMT PIC X(400).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 0 TO N M R.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PROCEDURE CBL_ST_ADD"
             "(A IN NUMBER, B IN OUT NUMBER) IS"
             " BEGIN B := B + A; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE FUNCTION CBL_ST_TWICE"
             "(N IN NUMBER, M OUT NUMBER) RETURN NUMBER IS"
             " BEGIN M := N + 1; RETURN N * 2; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PACKAGE CBL_ST_PKG AS"
             " R NUMBER := 10;"
             " FUNCTION TWICE(N NUMBER) RETURN NUMBER;"
             " PROCEDURE ADD(A NUMBER, B IN OUT NUMBER);"
             " END CBL_ST_PKG;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PACKAGE BODY CBL_ST_PKG AS"
             " FUNCTION TWICE(N NUMBER) RETURN NUMBER IS"
             " BEGIN R := R + 1; RETURN N * 2; END;"
             " PROCEDURE ADD(A NUMBER, B IN OUT NUMBER) IS"
             " BEGIN B := B + A; END; END CBL_ST_PKG;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
      * A block which calls a stored procedure and a function.
           EXEC SQL EXECUTE
             DECLARE X NUMBER := 5; Y NUMBER := 10;
             BEGIN CBL_ST_ADD(X, Y); :N := Y; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "N" SHOWN-N.
           EXEC SQL EXECUTE
             DECLARE X NUMBER := 21; Y NUMBER; Z NUMBER;
             BEGIN Z := CBL_ST_TWICE(X, Y); :N := Z; :M := Y; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "N" SHOWN-N.
           MOVE M TO SHOWN-N.
           DISPLAY "M" SHOWN-N.
      * The CALL of SQL, of a procedure and of a function.
           MOVE 3 TO N. MOVE 4 TO M.
           EXEC SQL CALL CBL_ST_ADD(:N, :M) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE M TO SHOWN-N.
           DISPLAY "M" SHOWN-N.
           MOVE 5 TO N. MOVE 0 TO M R.
           EXEC SQL CALL CBL_ST_TWICE(:N, :M) INTO :R END-EXEC.
           PERFORM SHOW-CODE.
           MOVE R TO SHOWN-N.
           DISPLAY "R" SHOWN-N.
           MOVE M TO SHOWN-N.
           DISPLAY "M" SHOWN-N.
           EXEC SQL CALL CBL_ST_NOSUCH(:N) END-EXEC.
           PERFORM SHOW-CODE.
      * A package: its function and its variable keep between calls.
           MOVE 0 TO N R.
           EXEC SQL EXECUTE
             BEGIN :R := CBL_ST_PKG.TWICE(4); :N := CBL_ST_PKG.R; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE R TO SHOWN-N.
           DISPLAY "R" SHOWN-N.
           MOVE N TO SHOWN-N.
           DISPLAY "N" SHOWN-N.
           MOVE 0 TO N R.
           EXEC SQL EXECUTE
             DECLARE X NUMBER := 1; Y NUMBER := 2;
             BEGIN CBL_ST_PKG.ADD(X, Y);
               :R := CBL_ST_PKG.TWICE(1); :N := Y; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE R TO SHOWN-N.
           DISPLAY "R" SHOWN-N.
           MOVE N TO SHOWN-N.
           DISPLAY "N" SHOWN-N.
      * A second CREATE without OR REPLACE, and DROP of what is not
      * there.
           MOVE SPACES TO STMT.
           STRING "CREATE PROCEDURE CBL_ST_DUP IS BEGIN NULL; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP PROCEDURE CBL_ST_DUP END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP PROCEDURE CBL_ST_NOSUCH END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP PACKAGE CBL_ST_PKG END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP FUNCTION CBL_ST_TWICE END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP PROCEDURE CBL_ST_ADD END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
