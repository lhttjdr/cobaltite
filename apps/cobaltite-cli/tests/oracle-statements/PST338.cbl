       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST338.
      * PST338: OPEN of an open cursor of a prepared query again without
      * CLOSE, with RELEASE_CURSOR=YES.
      * Expected: the first row is fetched again: the parsed statement
      * is there until CLOSE (Programmer's Guide 10.2, C-6, C-8).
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
             'DROP TABLE CBL_PS338'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS338 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL INSERT INTO CBL_PS338 VALUES (1, 'a') END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT K FROM CBL_PS338' END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "fetch" E1.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "fetch" E1.
           EXEC SQL CLOSE C1 END-EXEC.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS338 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
