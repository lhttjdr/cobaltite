       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST084.
      * PST084: EXECUTE USING with fewer host variables than
      * place-holders. Expected: refused where it runs: every
      * place-holder must have one, and no page has the error (G 10.2,
      * 9-11).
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
             'DROP TABLE CBL_PS084'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS084 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS084 VALUES (:A, :B)' END-EXEC.
           EXEC SQL EXECUTE S1 USING :N END-EXEC.
           IF SQLCODE < 0 DISPLAY "fewer: error" END-IF.
           EXEC SQL EXECUTE S1 USING :N, :V, :N END-EXEC.
           IF SQLCODE < 0 DISPLAY "more: error" END-IF.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS084
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS084 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
