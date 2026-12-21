       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAOVERLOAD.
      * Pro*COBOL with a database: overloaded subprograms of a package
      * and
      * of a block, and their errors, on Oracle Database and with the
      * interpreter of PL/SQL (overload.toml, overload.interpreter). The
      * same comes out each way (LR 23, ch. 8, "Overloading Subprogram
      * Names", "Overload Errors"; ch. 9, "Static References";
      * ch. 15, "CREATE PACKAGE BODY"; Pro*COBOL Guide 23, 6-16).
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
       01 N1 PIC S9(4).
       01 N2 PIC S9(4).
       01 S PIC X(20).
       01 STMT PIC X(1000).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 0 TO N1 N2.
           MOVE SPACES TO S.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PACKAGE CBL_OV_PKG AS"
             " R VARCHAR2(20);"
             " PROCEDURE P(X NUMBER);"
             " PROCEDURE P(X VARCHAR2);"
             " FUNCTION F(X NUMBER) RETURN NUMBER;"
             " FUNCTION F(X VARCHAR2) RETURN VARCHAR2;"
             " END CBL_OV_PKG;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PACKAGE BODY CBL_OV_PKG AS"
             " PROCEDURE P(X NUMBER) IS BEGIN R := 'num'; END;"
             " PROCEDURE P(X VARCHAR2) IS BEGIN R := 'str'; END;"
             " FUNCTION F(X NUMBER) RETURN NUMBER IS"
             " BEGIN RETURN 1; END;"
             " FUNCTION F(X VARCHAR2) RETURN VARCHAR2 IS"
             " BEGIN RETURN 'a'; END;"
             " PROCEDURE HIDDEN(X NUMBER) IS BEGIN NULL; END;"
             " END CBL_OV_PKG;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
      * The overloads of the package.
           EXEC SQL EXECUTE
             BEGIN
               CBL_OV_PKG.P(1);
               :S := CBL_OV_PKG.R || CBL_OV_PKG.F(1);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "PKG1 " S.
           EXEC SQL EXECUTE
             BEGIN
               CBL_OV_PKG.P('a');
               :S := CBL_OV_PKG.R || CBL_OV_PKG.F('a');
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "PKG2 " S.
      * The overloads of a block.
           EXEC SQL EXECUTE
             DECLARE
               PROCEDURE P(X NUMBER) IS BEGIN :S := 'num'; END;
               PROCEDURE P(X VARCHAR2) IS BEGIN :S := 'str'; END;
             BEGIN
               P(1);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "LOC1 " S.
           EXEC SQL EXECUTE
             DECLARE
               PROCEDURE P(X NUMBER) IS BEGIN :S := 'num'; END;
               PROCEDURE P(X VARCHAR2) IS BEGIN :S := 'str'; END;
             BEGIN
               P('a');
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "LOC2 " S.
      * A function and a procedure of one parameter list.
           EXEC SQL EXECUTE
             DECLARE
               PROCEDURE P(X NUMBER) IS BEGIN :N1 := 10; END;
               FUNCTION P(X NUMBER) RETURN NUMBER IS
               BEGIN RETURN 7; END;
             BEGIN
               P(1);
               :N2 := P(1);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N1 TO SHOWN-N.
           DISPLAY "PROC" SHOWN-N.
           MOVE N2 TO SHOWN-N.
           DISPLAY "FUNC" SHOWN-N.
      * NULL matches two overloads.
           EXEC SQL EXECUTE
             DECLARE
               PROCEDURE P(X NUMBER) IS BEGIN NULL; END;
               PROCEDURE P(X VARCHAR2) IS BEGIN NULL; END;
             BEGIN
               P(NULL);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
      * A subprogram which the specification does not declare.
           EXEC SQL EXECUTE
             BEGIN
               CBL_OV_PKG.HIDDEN(1);
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP PACKAGE CBL_OV_PKG END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
