       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORASTOREDSQL.
      * Pro*COBOL with a database: stored subprograms and packages whose
      * SQL (SELECT INTO, INSERT, UPDATE, DELETE, COMMIT) goes to the
      * database, or to the answers of storedsql.toml with the
      * interpreter of PL/SQL without connect, or to the database
      * beside the interpreter (storedsql.interpreter). The same comes
      * out each way (Pro*COBOL Programmer's Guide 23, 6-16; PL/SQL
      * Language Reference 23, ch. 7 and ch. 15).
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
       01 N3 PIC S9(4).
       01 S PIC X(20).
       01 STMT PIC X(1000).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
      * Java refuses a block below (T0387), after CREATE TABLE, which
      * leaves the table: it is dropped first, its SQLCODE not shown.
           EXEC SQL DROP TABLE CBL_SS_T END-EXEC.
           MOVE 0 TO N1 N2 N3.
           MOVE SPACES TO S.
           EXEC SQL CREATE TABLE CBL_SS_T
             (ID NUMBER, NAME VARCHAR2(20)) END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PROCEDURE CBL_SS_ALL"
             "(P_ID IN NUMBER, P_NAME IN VARCHAR2,"
             " O_INSERT OUT NUMBER, O_SELECT OUT VARCHAR2,"
             " O_UPDATE OUT NUMBER, O_DELETE OUT NUMBER) IS"
             " BEGIN"
             " INSERT INTO CBL_SS_T (ID, NAME)"
             " VALUES (P_ID, P_NAME);"
             " O_INSERT := SQL%ROWCOUNT;"
             " SELECT NAME INTO O_SELECT FROM CBL_SS_T"
             " WHERE ID = P_ID;"
             " UPDATE CBL_SS_T SET NAME = NAME || '!'"
             " WHERE ID = P_ID;"
             " O_UPDATE := SQL%ROWCOUNT;"
             " SELECT NAME INTO O_SELECT FROM CBL_SS_T"
             " WHERE ID = P_ID;"
             " DELETE FROM CBL_SS_T WHERE ID = P_ID;"
             " O_DELETE := SQL%ROWCOUNT;"
             " COMMIT; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
      * A block calls the stored procedure: its SQL writes and reads.
           EXEC SQL EXECUTE
             DECLARE A NUMBER; B VARCHAR2(20); C NUMBER;
               D NUMBER;
             BEGIN
               CBL_SS_ALL(7, 'abc', A, B, C, D);
               :N1 := A; :N2 := C; :N3 := D; :S := B;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N1 TO SHOWN-N.
           DISPLAY "N1" SHOWN-N " S " S.
           MOVE N2 TO SHOWN-N.
           DISPLAY "N2" SHOWN-N.
           MOVE N3 TO SHOWN-N.
           DISPLAY "N3" SHOWN-N.
      * A package whose subprogram reads R in SQL and writes R from
      * SQL; its value stays between the blocks.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PACKAGE CBL_SS_PKG AS"
             " R NUMBER := 100;"
             " PROCEDURE BUMP(P_D IN NUMBER);"
             " FUNCTION TOTAL RETURN NUMBER;"
             " END CBL_SS_PKG;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PACKAGE BODY CBL_SS_PKG AS"
             " PROCEDURE BUMP(P_D IN NUMBER) IS"
             " BEGIN"
             " INSERT INTO CBL_SS_T (ID, NAME)"
             " VALUES (R + P_D, 'pkg');"
             " SELECT COUNT(*) INTO R FROM CBL_SS_T;"
             " END;"
             " FUNCTION TOTAL RETURN NUMBER IS"
             " BEGIN RETURN R; END;"
             " END CBL_SS_PKG;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN
               CBL_SS_PKG.BUMP(5);
               :N1 := CBL_SS_PKG.TOTAL;
               :N2 := CBL_SS_PKG.R;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N1 TO SHOWN-N.
           DISPLAY "T1" SHOWN-N.
           MOVE N2 TO SHOWN-N.
           DISPLAY "R1" SHOWN-N.
           EXEC SQL EXECUTE
             BEGIN
               CBL_SS_PKG.BUMP(5);
               :N1 := CBL_SS_PKG.TOTAL;
               :N2 := CBL_SS_PKG.R;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE N1 TO SHOWN-N.
           DISPLAY "T2" SHOWN-N.
           MOVE N2 TO SHOWN-N.
           DISPLAY "R2" SHOWN-N.
           EXEC SQL DROP PACKAGE CBL_SS_PKG END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP PROCEDURE CBL_SS_ALL END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DROP TABLE CBL_SS_T END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
