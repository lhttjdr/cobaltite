       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST351.
      * PST351: EXECUTE of a prepared query with USING, with
      * --unspecified USQ133=unguaranteed.
      * Expected: executed with the value of the host variable, SQLCODE
      * 0, with the warning (Programmer's Guide 10.2, 9-3, 9-6, 9-10).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS351'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS351 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL INSERT INTO CBL_PS351 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS351 VALUES (2, 'b') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           MOVE 1 TO N.
           EXEC SQL PREPARE S1 FROM
             'SELECT V FROM CBL_PS351 WHERE K = :K' END-EXEC.
           EXEC SQL EXECUTE S1 USING :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS351 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
