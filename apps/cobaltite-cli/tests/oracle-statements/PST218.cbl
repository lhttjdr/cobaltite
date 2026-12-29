       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST218.
      * PST218: the same where the second PREPARE has an error, with an
      * OPEN before the UPDATE; then DELETE. Expected: OPEN is
      * ORA-01003, so the cursor is not open: SQL-02118 for both, and no
      * row is changed (Programmer's Guide 10.2, 5-12, 8-24 (Table 8-4);
      * Database Error Messages 19, 72-14, 154-3).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 N PIC S9(4) COMP.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS218'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS218 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS218 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS218 VALUES (2, 'b') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT K FROM CBL_PS218 FOR UPDATE'
             END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE N TO E1.
           DISPLAY "first" E1.
           EXEC SQL PREPARE S1 FROM 'SELECT Q FROM CBL_PS218' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL UPDATE CBL_PS218 SET V = 'x' WHERE CURRENT OF C1
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "update" E1.
           EXEC SQL DELETE FROM CBL_PS218 WHERE CURRENT OF C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "delete" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS218 WHERE V
             <> 'x' END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS218 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
