       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST355.
      * PST355: a cursor for a prepared query, with OPEN, FETCH and
      * CLOSE.
      * Expected: the rows are fetched: the way of the guide for a query
      * (Programmer's Guide 10.2, 9-14, 9-15).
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
             'DROP TABLE CBL_PS355'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS355 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL INSERT INTO CBL_PS355 VALUES (1, 'a') END-EXEC.
           EXEC SQL INSERT INTO CBL_PS355 VALUES (2, 'b') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT K FROM CBL_PS355 ORDER BY K'
             END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "fetch" E1.
           MOVE N TO E1.
           DISPLAY "k" E1.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "close" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS355 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
