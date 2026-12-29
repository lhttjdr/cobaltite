       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST295.
      * PST295: EXECUTE with FOR and a host table of a statement
      * prepared at another connection.
      * Expected: refused where it runs (USQ126), and nothing is
      * executed: no page says what it gives there (Programmer's Guide
      * 10.2, 3-6, 9-21).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
       01 KEYS-OF-ROWS.
          05 KS PIC S9(4) COMP OCCURS 2.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS295'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS295 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL DECLARE DB1 DATABASE END-EXEC.
           EXEC SQL AT DB1 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DECLARE DB2 DATABASE END-EXEC.
           EXEC SQL AT DB2 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE "DB1" TO DBN.
           EXEC SQL AT :DBN DECLARE S1 STATEMENT END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS295 (K) VALUES (:A)' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           MOVE "DB2" TO DBN.
           MOVE 1 TO KS(1).
           MOVE 2 TO KS(2).
           MOVE 2 TO N.
           EXEC SQL FOR :N EXECUTE S1 USING :KS END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS295 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
