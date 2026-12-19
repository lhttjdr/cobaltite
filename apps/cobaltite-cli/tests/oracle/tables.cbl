       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORATABLES.
      * Pro*COBOL with a database: host tables in INSERT, UPDATE,
      * DELETE, dynamic SQL and SELECT INTO, each one execution for
      * all their elements, and SQLERRD(3) (Pro*COBOL Programmer's Guide
      * 10.2, 7-5 to 7-12). The same with the answers of tables.toml.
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
       01 IN-ROWS.
          05 EMPNOS PIC S9(4) OCCURS 3.
          05 NAMES PIC X(10) OCCURS 3.
       01 OUT-ROWS.
          05 GOT-EMPNOS PIC S9(4) OCCURS 4.
          05 GOT-NAMES PIC X(10) OCCURS 4.
       01 N PIC S9(4) COMP.
       01 I PIC S9(4) COMP.
       01 STMT PIC X(60).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE
             BEGIN
               EXECUTE IMMEDIATE 'DROP TABLE CBL_TB';
             EXCEPTION WHEN OTHERS THEN NULL;
             END;
           END-EXEC.
           EXEC SQL CREATE TABLE CBL_TB (EMPNO NUMBER(4)
             CONSTRAINT CBL_TB_PK PRIMARY KEY, ENAME VARCHAR2(10))
           END-EXEC.
      * Three rows in one INSERT.
           MOVE 1 TO EMPNOS(1). MOVE "ONE" TO NAMES(1).
           MOVE 2 TO EMPNOS(2). MOVE "TWO" TO NAMES(2).
           MOVE 3 TO EMPNOS(3). MOVE "THREE" TO NAMES(3).
           EXEC SQL INSERT INTO CBL_TB VALUES (:EMPNOS, :NAMES)
           END-EXEC.
           PERFORM SHOW-CODE.
      * FOR :N takes the first N elements.
           MOVE 4 TO EMPNOS(1). MOVE "FOUR" TO NAMES(1).
           MOVE 5 TO EMPNOS(2). MOVE "FIVE" TO NAMES(2).
           MOVE 2 TO N.
           EXEC SQL FOR :N INSERT INTO CBL_TB VALUES (:EMPNOS, :NAMES)
           END-EXEC.
           PERFORM SHOW-CODE.
      * An error at the second row: SQLERRD(3) has the one before it.
           MOVE 6 TO EMPNOS(1). MOVE 1 TO EMPNOS(2).
           MOVE 7 TO EMPNOS(3).
           EXEC SQL INSERT INTO CBL_TB VALUES (:EMPNOS, :NAMES)
           END-EXEC.
           PERFORM SHOW-CODE.
      * UPDATE and DELETE: the rows of all elements together.
           MOVE 1 TO EMPNOS(1). MOVE 9 TO EMPNOS(2).
           MOVE 2 TO EMPNOS(3).
           EXEC SQL UPDATE CBL_TB SET ENAME = LOWER(ENAME)
             WHERE EMPNO = :EMPNOS END-EXEC.
           PERFORM SHOW-CODE.
           MOVE 8 TO EMPNOS(1). MOVE 9 TO EMPNOS(2).
           MOVE 7 TO EMPNOS(3).
           EXEC SQL UPDATE CBL_TB SET ENAME = 'X'
             WHERE EMPNO = :EMPNOS END-EXEC.
           PERFORM SHOW-CODE.
      * Dynamic SQL with tables in USING.
           MOVE 10 TO EMPNOS(1). MOVE "TEN" TO NAMES(1).
           MOVE 11 TO EMPNOS(2). MOVE "ELEVEN" TO NAMES(2).
           MOVE 12 TO EMPNOS(3). MOVE "TWELVE" TO NAMES(3).
           MOVE "INSERT INTO CBL_TB VALUES (:A, :B)" TO STMT.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL EXECUTE S1 USING :EMPNOS, :NAMES END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL DELETE FROM CBL_TB WHERE EMPNO = :EMPNOS END-EXEC.
           PERFORM SHOW-CODE.
      * SELECT INTO tables of 4: just as many rows.
           EXEC SQL SELECT EMPNO, ENAME INTO :GOT-EMPNOS, :GOT-NAMES
             FROM CBL_TB WHERE EMPNO < 5 ORDER BY EMPNO END-EXEC.
           PERFORM SHOW-CODE.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             MOVE GOT-EMPNOS(I) TO SHOWN-N
             DISPLAY "ROW" SHOWN-N " " GOT-NAMES(I)
           END-PERFORM.
      * More rows than that: SQL-02112. None: NOT FOUND.
           EXEC SQL SELECT EMPNO, ENAME INTO :GOT-EMPNOS, :GOT-NAMES
             FROM CBL_TB END-EXEC.
      * What SQLERRD(3) is then the guide does not tell (7-6).
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           EXEC SQL SELECT EMPNO, ENAME INTO :GOT-EMPNOS, :GOT-NAMES
             FROM CBL_TB WHERE EMPNO > 100 END-EXEC.
           PERFORM SHOW-CODE.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_TB END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N " ROWS " SQLERRD(3).
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
