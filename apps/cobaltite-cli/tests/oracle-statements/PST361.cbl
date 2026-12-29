       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST361.
      * PST361: a cursor of a prepared query opened with
      * RELEASE_CURSOR=YES, then with RELEASE_CURSOR=NO by an OPEN which
      * ends with the error of a row fetched ahead, and OPEN again.
      * Expected: the third OPEN is refused where it runs (USQ129): the
      * failed one closed the cursor which was opened with
      * RELEASE_CURSOR=YES (Programmer's Guide 10.2, 9-4, 14-26, C-8).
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
             'DROP TABLE CBL_PS361'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS361 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL INSERT INTO CBL_PS361 VALUES (2, 'a') END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT 12 / (1 - K) FROM CBL_PS361'
             END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC ORACLE OPTION (PREFETCH=1) END-EXEC.
           EXEC ORACLE OPTION (RELEASE_CURSOR=YES) END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "fetch" E1.
           EXEC ORACLE OPTION (RELEASE_CURSOR=NO) END-EXEC.
           EXEC SQL UPDATE CBL_PS361 SET K = 1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS361 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
