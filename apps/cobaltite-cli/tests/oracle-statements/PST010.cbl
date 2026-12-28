       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST010.
      * PST010: WHENEVER in a branch of IF which is not taken. Expected:
      * it holds for the statements after it in the source all the same
      * (G 10.2, 8-15).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       01 FLAG PIC X VALUE "N".
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS010'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS010 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           IF FLAG = "Y"
             EXEC SQL WHENEVER SQLERROR DO PERFORM HANDLER END-EXEC
             DISPLAY "not here"
           END-IF.
           EXEC SQL INSERT INTO CBL_PS010 VALUES (NULL, 'b') END-EXEC.
           DISPLAY "after".
           GO TO FINISH.
       HANDLER.
           MOVE SQLCODE TO E1.
           DISPLAY "handler" E1.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS010 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
