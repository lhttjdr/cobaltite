       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST195.
      * PST195: OPEN of a cursor of a prepared INSERT with USING, CLOSE,
      * and OPEN again after CLOSE and without it. Expected: each OPEN
      * executes the INSERT; 0, and SQLERRD(3) is 1; CLOSE is 0
      * (Programmer's Guide 10.2, 11-22, 11-25; Sample Program 10,
      * 11-34; 8-9).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 N PIC S9(4) COMP.
       01 V PIC X(3).
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS195'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS195 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS195 VALUES (:A, :B)' END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           MOVE 1 TO N.
           MOVE "a" TO V.
           EXEC SQL OPEN C1 USING :N, :V END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           MOVE SQLERRD(3) TO E1.
           DISPLAY "count" E1.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "close" E1.
           MOVE 2 TO N.
           EXEC SQL OPEN C1 USING :N, :V END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           MOVE 3 TO N.
           EXEC SQL OPEN C1 USING :N, :V END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS195
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           EXEC SQL CLOSE C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "close" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS195 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
