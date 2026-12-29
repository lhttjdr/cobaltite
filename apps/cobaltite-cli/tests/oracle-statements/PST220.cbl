       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST220.
      * PST220: EXECUTE of a prepared TRUNCATE after COMMIT, with
      * MODE=ANSI and --unspecified USQ122=measured. Expected: 0, and
      * nothing is executed: PREPARE did it (Programmer's Guide 10.2,
      * 9-4, 9-10; measured on Oracle Database Free 23.26:
      * docs/evidence/README.md, "Pro\*COBOL: what PREPARE does at the
      * database").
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
             'DROP TABLE CBL_PS220'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS220 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL PREPARE S1 FROM 'TRUNCATE TABLE CBL_PS220' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL INSERT INTO CBL_PS220 VALUES (1, 'a') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS220
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS220 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
