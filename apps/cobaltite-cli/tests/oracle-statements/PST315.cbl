       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST315.
      * PST315: EXECUTE of a prepared TRUNCATE after another data
      * definition statement, with MODE=ANSI.
      * Expected: refused where it runs (USQ122): the data definition
      * statement ended the transaction, as COMMIT does (Programmer's
      * Guide 10.2, 9-4, 9-10, E-57).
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
             'DROP TABLE CBL_PS315'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS315 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL PREPARE S1 FROM 'TRUNCATE TABLE CBL_PS315' END-EXEC.
           EXEC SQL ALTER TABLE CBL_PS315 ADD (W NUMBER) END-EXEC.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS315 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
