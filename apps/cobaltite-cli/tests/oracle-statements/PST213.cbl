       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST213.
      * PST213: the example of docs/using/input/databases.md: a TRUNCATE
      * which is prepared each time that it is to run. Expected: each
      * time the table is empty after it (Programmer's Guide 10.2, 9-4).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 N PIC S9(4) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS213'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS213 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           PERFORM 2 TIMES
             EXEC SQL INSERT INTO CBL_PS213 VALUES (1, 'a')
               END-EXEC
             EXEC SQL PREPARE S1 FROM 'TRUNCATE TABLE CBL_PS213'
               END-EXEC
             EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS213
               END-EXEC
             MOVE ROWCNT TO E1
             DISPLAY "rows" E1
           END-PERFORM.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS213 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
