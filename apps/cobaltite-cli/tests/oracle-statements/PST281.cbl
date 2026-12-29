       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST281.
      * PST281: a statement prepared at one connection, and EXECUTE
      * after the host variable of AT names another, with --unspecified
      * USQ126=unguaranteed.
      * Expected: it is executed at the other connection, with the
      * warning (Programmer's Guide 10.2, 3-6, 9-21).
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
             'DROP TABLE CBL_PS281'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS281 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL DECLARE DB1 DATABASE END-EXEC.
           EXEC SQL AT DB1 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DECLARE DB2 DATABASE END-EXEC.
           EXEC SQL AT DB2 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE "DB1" TO DBN.
           EXEC SQL AT :DBN DECLARE S1 STATEMENT END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS281 VALUES (1, ''a'')' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           MOVE "DB2" TO DBN.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL AT DB1 SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS281
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           EXEC SQL AT DB2 SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS281
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           EXEC SQL AT DB2 COMMIT END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS281
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS281 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
