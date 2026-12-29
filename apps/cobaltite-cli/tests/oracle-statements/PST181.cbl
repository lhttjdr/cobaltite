       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST181.
      * PST181: SQLERRD(5) and SQLERRMC after PREPARE of a text with an
      * error. Expected: the offset of the error in the text, from 0;
      * the message of the error (Programmer's Guide 10.2, 8-8, 9-14).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS181'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS181 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT K FROM CBL_PS_NONE'
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "table" E1.
           MOVE SQLERRD(5) TO E1.
           DISPLAY "offset" E1.
           DISPLAY SQLERRMC(1:10).
           EXEC SQL PREPARE S1 FROM
             'SELECT V FROM CBL_PS181 WHERE Q = 1' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "column" E1.
           MOVE SQLERRD(5) TO E1.
           DISPLAY "offset" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS181 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
