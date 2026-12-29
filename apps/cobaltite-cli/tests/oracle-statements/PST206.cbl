       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST206.
      * PST206: the same where the second PREPARE has an error, with an
      * OPEN before the FETCH. Expected: OPEN is ORA-01003; FETCH is
      * refused where it runs (USQ077), as after any OPEN which failed,
      * and gives no row of the first query (Database Error Messages
      * 19, 72-14; Programmer's Guide 10.2, 5-11, 9-14, E-10).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 N PIC S9(4) COMP.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS206'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS206 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS206 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS206 VALUES (2, 'b') END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT K FROM CBL_PS206 ORDER BY K'
             END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE N TO E1.
           DISPLAY "first" E1.
           EXEC SQL PREPARE S1 FROM 'SELECT Q FROM CBL_PS206' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           DISPLAY "after".
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS206 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
