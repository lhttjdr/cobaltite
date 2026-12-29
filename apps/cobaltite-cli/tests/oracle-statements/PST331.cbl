       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST331.
      * PST331: a locator got at one connection, and LOB READ without
      * AT, at the default one.
      * Expected: refused where it runs, and nothing is read: a locator
      * is not for another session, and LOBs of another connection are
      * not supported (Programmer's Guide 10.2, 13-3, 13-7).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
       01 LOC SQL-CLOB.
       01 AMT PIC S9(9) COMP.
       01 BUF PIC X(5).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS331'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS331 (K NUMBER, V CLOB) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS331 VALUES (1, 'HELLO') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL DECLARE DB1 DATABASE END-EXEC.
           EXEC SQL AT DB1 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL ALLOCATE :LOC END-EXEC.
           EXEC SQL AT DB1 SELECT V INTO :LOC FROM CBL_PS331 WHERE K = 1
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "select" E1.
           MOVE 5 TO AMT.
           EXEC SQL AT DB1 LOB READ :AMT FROM :LOC INTO :BUF END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "read" E1.
           EXEC SQL LOB READ :AMT FROM :LOC INTO :BUF END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "read" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS331 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
