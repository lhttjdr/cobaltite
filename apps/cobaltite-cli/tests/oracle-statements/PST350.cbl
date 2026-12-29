       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST350.
      * PST350: EXECUTE and EXECUTE IMMEDIATE of queries, with
      * --unspecified USQ133=unguaranteed.
      * Expected: both are executed with SQLCODE 0 and their rows are
      * discarded, with the warning, and the program goes on
      * (Programmer's Guide 10.2, 9-3, 9-6, 9-10).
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
             'DROP TABLE CBL_PS350'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS350 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL INSERT INTO CBL_PS350 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS350 VALUES (2, 'b') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT K FROM CBL_PS350 FOR UPDATE'
             END-EXEC.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL EXECUTE IMMEDIATE
             'WITH Q AS (SELECT K FROM CBL_PS350) SELECT K FROM Q'
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS350
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS350 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
