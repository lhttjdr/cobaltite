       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST329.
      * PST329: a cursor with a row fetched in the default runtime
      * context, and UPDATE ... WHERE CURRENT OF in another context,
      * where it is open without a FETCH.
      * Expected: SQL-02118, and no row is changed: the cursor of that
      * context has no current row (Programmer's Guide 10.2, 12-6, 12-7,
      * 5-12; Database Error Messages 10.2, SQL-02118).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
       01 CTX1 SQL-CONTEXT.
       01 CTX2 SQL-CONTEXT.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS329'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS329 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL INSERT INTO CBL_PS329 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS329 VALUES (2, 'a') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT K FROM CBL_PS329 WHERE
             K = :N FOR UPDATE END-EXEC.
           MOVE 1 TO N.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "fetch" E1.
           EXEC SQL CONTEXT ALLOCATE :CTX1 END-EXEC.
           EXEC SQL CONTEXT USE :CTX1 END-EXEC.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE 2 TO N.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL UPDATE CBL_PS329 SET V = 'one' WHERE CURRENT OF C1
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "update" E1.
           EXEC SQL CONTEXT USE :CTX1 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           EXEC SQL CONTEXT USE DEFAULT END-EXEC.
           EXEC SQL UPDATE CBL_PS329 SET V = 'own' WHERE CURRENT OF C1
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "update" E1.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS329 WHERE V
             = 'one' END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS329 WHERE K
             = 1 AND V = 'own' END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS329 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
