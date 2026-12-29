       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST187.
      * PST187: PREPARE of TRUNCATE after an INSERT, then ROLLBACK, an
      * INSERT, and EXECUTE twice. Expected: PREPARE executes it and
      * commits; EXECUTE is 0 and does nothing (Precompilers 1.8, ch.
      * 10; Pro*COBOL 8.0.3, ch. 11; Programmer's Guide 10.2, 9-4, 3-11;
      * measured on Oracle Database Free 23.26: docs/evidence/README.md,
      * "Pro\*COBOL: what PREPARE does at the database").
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS187'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS187 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS187B (K NUMBER) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS187B VALUES (1) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS187 VALUES (1, 'a') END-EXEC.
           EXEC SQL PREPARE S1 FROM 'TRUNCATE TABLE CBL_PS187B'
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS187
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "kept" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS187B
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "truncated" E1.
           EXEC SQL INSERT INTO CBL_PS187B VALUES (2) END-EXEC.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS187B
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS187B
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rolled back" E1.
           EXEC SQL DROP TABLE CBL_PS187B END-EXEC.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS187 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
