       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTANSI.
      * Pro*COBOL with a database: MODE=ANSI: a cut text without an
      * indicator is no error, the end of a cursor and INSERT of no
      * rows are 100 (Programmer's Guide 10.2, 4-20, 8-7, 8-9, 14-15,
      * 14-22). Rows of design/cases/procobol-host-variables.tsv. The
      * rows are read back by queries of the database, as text. Only
      * the database decides whether it can delete from the first
      * query: without it the program is refused there.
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
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 C-ED PIC -(6)9.
       01 R-ED PIC -(6)9.
       01 W8 PIC X(8).
       01 N-ED PIC -(9)9.9(4).
       01 I-ED PIC -(19)9.
       01 ROW-TEXT PIC X(80).
       01 ROW-IND PIC S9(4) COMP.
       01 SQLSTATE PIC X(5).
       01 C06-A PIC X(5) VALUE "zzzzz".
       01 U03-K PIC S9(4) COMP.
       01 U03-V PIC X(4).
       01 U03-I PIC S9(4) COMP.
       01 U03-J PIC S9(4) COMP.
           EXEC SQL DECLARE U03C1 CURSOR FOR SELECT K, V FROM CBL_U03
               ORDER BY K END-EXEC.
           EXEC SQL END DECLARE SECTION END-EXEC.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * c06: cut without an indicator, MODE=ANSI: no error (10.2 4-20,
      * 14-22; SQLWARN1 8-9).
           EXEC SQL SELECT 'abcdefg' INTO :C06-A FROM DUAL END-EXEC.
           PERFORM SHOW.
           DISPLAY "[" C06-A "]" SQLSTATE.
      * u03: MODE=ANSI: the end is 100, INSERT of no rows too (10.2
      * 8-7, 14-15).
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_U03'; EXCEPTION WHEN OTHERS THEN NULL; END;
             END-EXEC.
           EXEC SQL CREATE TABLE CBL_U03 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_U03 VALUES (1,'v1') END-EXEC.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL OPEN U03C1 END-EXEC.
           PERFORM SHOW.
           EXEC SQL FETCH U03C1 INTO :U03-K, :U03-V END-EXEC.
           PERFORM SHOW.
           EXEC SQL FETCH U03C1 INTO :U03-K, :U03-V END-EXEC.
           PERFORM SHOW.
           EXEC SQL INSERT INTO CBL_U03 SELECT 9, V FROM CBL_U03 WHERE K
             = 9 END-EXEC.
           PERFORM SHOW.
           DISPLAY SQLSTATE.
           EXEC SQL DROP TABLE CBL_U03 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO C-ED.
           MOVE SQLERRD(3) TO R-ED.
           MOVE SQLWARN TO W8.
           INSPECT W8 REPLACING ALL " " BY ".".
           DISPLAY "# " C-ED " " R-ED " " W8.
