       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST003.
      * PST003: WHENEVER in a program, the next program of the source
      * has a paragraph of the same name. Expected: the action holds
      * there too and goes to the paragraph of that program (G 10.2,
      * 8-15).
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
       01 N PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS003'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS003 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL WHENEVER NOT FOUND GOTO NONE-LEFT END-EXEC.
           CALL "PS003B".
           DISPLAY "main goes on".
           GO TO FINISH.
       NONE-LEFT.
           DISPLAY "main none".
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS003 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       END PROGRAM PST003.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PS003B.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 M PIC S9(4) COMP.
       PROCEDURE DIVISION.
           EXEC SQL SELECT K INTO :M FROM CBL_PS003 WHERE K = 9
             END-EXEC.
           DISPLAY "second goes on".
           EXIT PROGRAM.
       NONE-LEFT.
           DISPLAY "second none".
           EXIT PROGRAM.
       END PROGRAM PS003B.
