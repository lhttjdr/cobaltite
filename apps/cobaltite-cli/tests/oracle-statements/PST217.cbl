       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST217.
      * PST217: UPDATE WHERE CURRENT OF an open cursor after its
      * statement was prepared again, without OPEN. Expected: refused
      * where it runs, as the FETCH there is: the row is that of the
      * query before (Programmer's Guide 10.2, C-6, 5-12).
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
             'DROP TABLE CBL_PS217'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS217 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS217 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS217 VALUES (2, 'b') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT K FROM CBL_PS217 FOR UPDATE'
             END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE N TO E1.
           DISPLAY "first" E1.
           EXEC SQL PREPARE S1 FROM 'SELECT 7 FROM DUAL' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL UPDATE CBL_PS217 SET V = 'x' WHERE CURRENT OF C1
             END-EXEC.
           DISPLAY "after".
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS217 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
