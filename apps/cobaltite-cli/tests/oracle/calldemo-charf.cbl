       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACHARF.
      * Pro*COBOL with a database: with PICX=CHARF, the default, a PIC X
      * host table is CHARF, which "can only be mapped to PL/SQL tables
      * of type CHAR" (Pro*COBOL Programmer's Guide 10.2, 6-11, Table
      * 6-1): Oracle refuses it for a table of VARCHAR2. The same with
      * the answers of calldemo-charf.toml.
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
       01 NAMES OCCURS 2 TIMES PIC X(10).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE "A" TO NAMES(1). MOVE "B" TO NAMES(2).
           EXEC SQL EXECUTE
             DECLARE
               TYPE T IS TABLE OF VARCHAR2(10) INDEX BY BINARY_INTEGER;
               PROCEDURE P(X OUT T) IS BEGIN X(1) := 'Z'; END;
             BEGIN
               P(:NAMES);
             END;
           END-EXEC.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           DISPLAY SQLERRMC(1:SQLERRML).
           DISPLAY NAMES(1) NAMES(2).
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
