       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACALL.
      * Pro*COBOL with a database: CALL of a stored procedure, and
      * CALL ... INTO of a stored function, whose value goes into the
      * host variable of INTO (G E-9, 6-16). The same with the answers
      * of call.toml.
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
       01 R-IND PIC S9(4) COMP.
       01 STMT PIC X(200).
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-IND PIC -9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PROCEDURE CBL_ADD"
             "(A IN NUMBER, B IN OUT NUMBER) IS BEGIN B := B + A; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE FUNCTION CBL_TWICE"
             "(N IN NUMBER, M OUT NUMBER) RETURN NUMBER IS"
             " BEGIN M := N + 1; RETURN N * 2; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE FUNCTION CBL_NONE"
             " RETURN NUMBER IS BEGIN RETURN NULL; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
      * A procedure: its IN OUT parameter.
           MOVE 5 TO N. MOVE 10 TO M.
           EXEC SQL CALL CBL_ADD(:N, :M) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE M TO SHOWN-N.
           DISPLAY "M" SHOWN-N.
      * A function: its value into R, its OUT parameter into M.
           MOVE 21 TO N. MOVE 0 TO M R.
           EXEC SQL CALL CBL_TWICE(:N, :M) INTO :R END-EXEC.
           PERFORM SHOW-CODE.
           MOVE R TO SHOWN-N.
           DISPLAY "R" SHOWN-N.
           MOVE M TO SHOWN-N.
           DISPLAY "M" SHOWN-N.
      * NULL: with an indicator it is -1, without one ORA-01405.
           MOVE 0 TO R-IND.
           EXEC SQL CALL CBL_NONE() INTO :R:R-IND END-EXEC.
           PERFORM SHOW-CODE.
           MOVE R-IND TO SHOWN-IND.
           MOVE R TO SHOWN-N.
           DISPLAY "IND" SHOWN-IND " R" SHOWN-N.
           EXEC SQL CALL CBL_NONE() INTO :R END-EXEC.
           PERFORM SHOW-CODE.
      * A name which is not there.
           EXEC SQL CALL CBL_NOSUCH(:N) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP FUNCTION CBL_NONE END-EXEC.
           EXEC SQL DROP FUNCTION CBL_TWICE END-EXEC.
           EXEC SQL DROP PROCEDURE CBL_ADD END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
