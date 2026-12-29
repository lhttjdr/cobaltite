       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST299.
      * PST299: a statement prepared once, and a loop with EXECUTE and
      * COMMIT, with MODE=ANSI14.
      * Expected: both rows are there: the condition of the guide is
      * MODE=ANSI, and only ISO is the same (Programmer's Guide 10.2,
      * 9-10, 14-22).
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
             'DROP TABLE CBL_PS299'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS299 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS299 VALUES (1, ''a'')' END-EXEC.
           PERFORM 2 TIMES
             EXEC SQL EXECUTE S1 END-EXEC
             MOVE SQLCODE TO E1
             DISPLAY "execute" E1
             EXEC SQL COMMIT END-EXEC
           END-PERFORM.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS299
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS299 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
