       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAVDATE.
      * Pro*COBOL with a database: host variables of EXEC SQL VAR
      * ... IS DATE, of the 7 bytes of an Oracle DATE (G 10.2, 4-4,
      * 4-34), and ... IS BOOLEAN, TRUE for "true" and FALSE for 0
      * (G 23, 4.1.2.24), are sent as a DATE and a BOOLEAN, and a
      * block of PL/SQL gives them back as such. The same with the
      * answers of vardate.toml, and with the interpreter of PL/SQL.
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
       01 D PIC X(7).
           EXEC SQL VAR D IS DATE END-EXEC.
       01 BV PIC X(5) VALUE "true".
           EXEC SQL VAR BV IS BOOLEAN END-EXEC.
       01 BN PIC S9(4) COMP VALUE 0.
           EXEC SQL VAR BN IS BOOLEAN END-EXEC.
       01 TXT PIC X(19).
       01 N PIC S9(4) COMP.
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * A table of the run before, if any: its error is not shown.
           EXEC SQL DROP TABLE CBL_VD END-EXEC.
           EXEC SQL CREATE TABLE CBL_VD (K NUMBER(4), D DATE,
             B BOOLEAN) END-EXEC.
      * 2020-12-31 22:25:59: century and year plus 100, the time
      * plus 1 (4-4).
           MOVE X"78780C1F171A3C" TO D.
           EXEC SQL INSERT INTO CBL_VD VALUES (1, :D, :BV) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL INSERT INTO CBL_VD VALUES (2, :D, :BN) END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT TO_CHAR(D, 'YYYY-MM-DD HH24:MI:SS')
             INTO :TXT FROM CBL_VD WHERE K = 1 END-EXEC.
           DISPLAY "DATE " TXT.
           EXEC SQL SELECT K INTO :N FROM CBL_VD WHERE B END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "TRUE" SHOWN-N.
           EXEC SQL SELECT K INTO :N FROM CBL_VD WHERE NOT B END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "FALSE" SHOWN-N.
           EXEC SQL SELECT COUNT(*) INTO :N FROM CBL_VD WHERE D = :D
           END-EXEC.
           MOVE N TO SHOWN-N.
           DISPLAY "SAME" SHOWN-N.
      * A block gives them back.
           EXEC SQL EXECUTE BEGIN :D := :D + 1; END; END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL SELECT TO_CHAR(:D, 'YYYY-MM-DD HH24:MI:SS')
             INTO :TXT FROM DUAL END-EXEC.
           DISPLAY "NEXT " TXT.
           EXEC SQL EXECUTE BEGIN :BV := NOT :BV; END; END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "BV " BV.
           EXEC SQL DROP TABLE CBL_VD END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
