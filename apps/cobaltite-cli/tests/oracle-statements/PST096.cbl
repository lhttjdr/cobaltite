       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST096.
      * PST096: EXECUTE USING with more host variables than
      * place-holders. Expected: refused where it runs: no page says
      * whether SQLLIB gives its own error (SQLSTATE 07001 has no error
      * number) or ORA-01006 of the database (G 10.2, 9-11, 8-23 (Table
      * 8-4); Database Error Messages 19, 72-14; searched:
      * docs/evidence/README.md, "Pro\*COBOL: another number of host
      * variables").
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       01 N PIC S9(4) COMP VALUE 5.
       01 V PIC X(3) VALUE "abc".
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS096'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS096 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS096 VALUES (:A, :B)' END-EXEC.
           EXEC SQL EXECUTE S1 USING :N, :V, :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS096
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS096 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
