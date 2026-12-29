       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST292.
      * PST292: OPEN of a cursor declared with AT, whose host variable
      * has only spaces, for a query prepared without AT.
      * Expected: both are at the default connection, and the cursor
      * opens (Programmer's Guide 10.2, E-56).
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
             'DROP TABLE CBL_PS292'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS292 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL INSERT INTO CBL_PS292 VALUES (1, 'a') END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT K FROM CBL_PS292' END-EXEC.
           EXEC SQL AT :DBN DECLARE C1 CURSOR FOR S1 END-EXEC.
           MOVE SPACES TO DBN.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL FETCH C1 INTO :N END-EXEC.
           MOVE N TO E1.
           DISPLAY "row" E1.
           EXEC SQL CLOSE C1 END-EXEC.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS292 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
