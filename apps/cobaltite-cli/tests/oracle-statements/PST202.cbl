       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST202.
      * PST202: a data definition statement prepared at one connection,
      * and EXECUTE after the host variable of AT names another.
      * Expected: refused where it runs: PREPARE executed it at the
      * first one only, and no page says what it gives there
      * (Programmer's Guide 10.2, 3-6, 9-4, 9-21).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS202'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS202 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL DECLARE DB1 DATABASE END-EXEC.
           EXEC SQL AT DB1 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DECLARE DB2 DATABASE END-EXEC.
           EXEC SQL AT DB2 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL INSERT INTO CBL_PS202 VALUES (1, 'a') END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           MOVE "DB1" TO DBN.
           EXEC SQL AT :DBN DECLARE S1 STATEMENT END-EXEC.
           EXEC SQL PREPARE S1 FROM 'TRUNCATE TABLE CBL_PS202' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           MOVE "DB2" TO DBN.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS202 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
