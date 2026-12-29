       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST317.
      * PST317: FETCH of a cursor WITH HOLD after a COMMIT which ends
      * with ORA-02091.
      * Expected: the transaction was rolled back, which closes the
      * cursor as ROLLBACK does; the FETCH is refused where it runs
      * (USQ077) (Database Error Messages 19, 73-63; Programmer's Guide
      * 11.2, E-18; 19, Table 14-2 (CWH_SQL99)).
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
             'DROP TABLE CBL_PS317'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS317 (K NUMBER, V VARCHAR2(10)
             UNIQUE DEFERRABLE INITIALLY DEFERRED) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS317 VALUES (1, 'a') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR WITH HOLD FOR SELECT K FROM
             CBL_PS317 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL INSERT INTO CBL_PS317 VALUES (2, 'a') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "commit" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS317
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "fetch" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS317 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
