       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPLSQL.
      * Pro*COBOL with blocks of PL/SQL (G E-28, chapter 6), which
      * Oracle Database executes, and the interpreter of PL/SQL: with
      * plsql.toml, plsql = "interpreter" without the database, and
      * with the database and plsql = "interpreter"
      * (plsql.interpreter). The same comes out each way, the
      * messages of errors as well.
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
       01 NAME PIC X(5).
       01 NAME-IND PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-IND PIC -9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
      * Variables of the block, and host variables which it sets.
           MOVE 1 TO N. MOVE "x" TO NAME.
           EXEC SQL EXECUTE
             DECLARE X NUMBER := 8;
             BEGIN :N := X; :NAME := 'abc'; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "N" SHOWN-N " NAME " NAME.
      * NULL into a host variable with an indicator (G 6-2, 6-9).
           MOVE 0 TO NAME-IND.
           EXEC SQL EXECUTE
             BEGIN :NAME:NAME-IND := NULL; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE NAME-IND TO SHOWN-IND.
           DISPLAY "IND" SHOWN-IND " NAME " NAME.
      * An exception which no handler takes: VALUE_ERROR.
           EXEC SQL EXECUTE
             DECLARE X VARCHAR2(1); BEGIN X := 'ab'; END;
           END-EXEC.
           PERFORM SHOW-CODE.
      * A shorter message, whose first 70 bytes reach its last line,
      * Help: with the page of the error (Oracle 26ai, docs/evidence/).
           EXEC SQL EXECUTE
             DECLARE X NUMBER NOT NULL := 1; Y NUMBER;
             BEGIN X := Y; END;
           END-EXEC.
           PERFORM SHOW-CODE.
      * An error of the compilation: a name which is not declared.
           EXEC SQL EXECUTE
             BEGIN :N := Y; END;
           END-EXEC.
           PERFORM SHOW-CODE.
      * A block which sets :N, then raises: N keeps what it had, as
      * what a block sets is given back only when it ends without an
      * error (docs/translation/java.md).
           MOVE 7 TO N.
           EXEC SQL EXECUTE
             DECLARE X VARCHAR2(1);
             BEGIN :N := 5; X := 'ab'; END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N TO SHOWN-N.
           DISPLAY "N" SHOWN-N.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
