       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST219.
      * PST219: FETCH of a cursor with its own query after a second OPEN
      * which ends with an error. Expected: the error at OPEN; the FETCH
      * is refused where it runs (USQ077), as after any OPEN which
      * failed, and gives no row of the first OPEN (Programmer's Guide
      * 10.2, 5-11, E-10; docs/using/input/sql.md, USQ077).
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
             'DROP TABLE CBL_PS219'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS219 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS219 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS219 VALUES (2, 'b') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR SELECT K FROM CBL_PS219 ORDER
             BY K END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE N TO E1.
           DISPLAY "first" E1.
           EXEC SQL DROP TABLE CBL_PS219 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           DISPLAY "after".
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS219 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
