       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPKGBD.
      * Pro*COBOL with a database: CREATE PACKAGE and CREATE PACKAGE
      * BODY embedded (Pro*COBOL Programmer's Guide 23, 6.8.1, 6-16;
      * CALL Example, 6-18; SQLWARN5, 8-10). The body has :=, which is
      * an assignment of PL/SQL and not a host variable (PL/SQL Language
      * Reference 23, "CREATE PACKAGE Statement", 15-35 to 15-39, and
      * "CREATE PACKAGE BODY Statement", 15-39 to 15-41).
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
       01 N PIC S9(4) COMP VALUE 21.
       01 M PIC S9(4) COMP VALUE 0.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP PACKAGE CBL_PK';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE OR REPLACE PACKAGE CBL_PK AS
             FUNCTION TWICE(N NUMBER) RETURN NUMBER;
           END CBL_PK;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL CREATE OR REPLACE PACKAGE BODY CBL_PK AS
             R NUMBER := 0;
             FUNCTION TWICE(N NUMBER) RETURN NUMBER IS
             BEGIN
               R := N * 2;
               RETURN R;
             END;
           END CBL_PK;
           END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL EXECUTE
             BEGIN :M := CBL_PK.TWICE(:N); END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE M TO SHOWN-N.
           DISPLAY "M" SHOWN-N.
           EXEC SQL DROP PACKAGE CBL_PK END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
