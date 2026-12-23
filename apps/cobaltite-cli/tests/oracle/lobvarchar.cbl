       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORALOBVAR.
      * Pro*COBOL with a database, NLS_LANG of AL32UTF8
      * (lobvarchar.database): LOB WRITE from a VARCHAR sends the
      * bytes of the AMOUNT characters of its buffer, in the character
      * set of the client (G 10.2, 13-17; 12.2, 4-33): X'E38182' for
      * one character, which the CLOB then has (LENGTH 1, DUMP of the
      * three bytes). There is no lobvarchar.toml: the DELETE of a
      * subquery is only for the database to decide, so without it
      * refused.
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
       01 CL SQL-CLOB.
       01 VBUF PIC X(12) VARYING.
       01 AMT PIC S9(9) COMP.
       01 N1 PIC S9(9) COMP.
       01 SHOWN-N PIC -(8)9.
       01 DMP PIC X(40).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * A table of the run before, if any: its error is not shown.
           EXEC SQL DROP TABLE CBL_LV END-EXEC.
           EXEC SQL CREATE TABLE CBL_LV (K NUMBER(4), C CLOB)
           END-EXEC.
           EXEC SQL INSERT INTO CBL_LV VALUES (1, EMPTY_CLOB())
           END-EXEC.
      * Only the database decides whether it can delete from this
      * subquery: without the database the program is refused here.
           EXEC SQL DELETE FROM (SELECT K, C FROM CBL_LV MODEL
             DIMENSION BY (K) MEASURES (C) RULES (C[2] = C[1]))
           END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL SELECT C INTO :CL FROM CBL_LV WHERE K = 1
             FOR UPDATE END-EXEC.
      * The VARCHAR holds one character in three bytes and AB after
      * it: AMOUNT 1 sends the three bytes only.
           MOVE X'E381824142' TO VBUF-ARR.
           MOVE 5 TO VBUF-LEN.
           MOVE 1 TO AMT.
           EXEC SQL LOB WRITE :AMT FROM :VBUF INTO :CL END-EXEC.
           PERFORM SHOW-CODE.
           MOVE AMT TO SHOWN-N.
           DISPLAY "AMOUNT" SHOWN-N.
           EXEC SQL LOB DESCRIBE :CL GET LENGTH INTO :N1 END-EXEC.
           MOVE N1 TO SHOWN-N.
           DISPLAY "LENGTH" SHOWN-N.
           EXEC SQL COMMIT WORK END-EXEC.
           EXEC SQL SELECT DUMP(DBMS_LOB.SUBSTR(C, 10, 1))
             INTO :DMP FROM CBL_LV WHERE K = 1 END-EXEC.
           DISPLAY "DUMP " DMP.
           EXEC SQL DROP TABLE CBL_LV END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
