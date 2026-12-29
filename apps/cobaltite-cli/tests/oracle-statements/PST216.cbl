       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST216.
      * PST216: a PREPARE with an error in a contained program, where
      * the program which contains it prepared the statement before.
      * Expected: ORA-01003 at EXECUTE in the outer one: one statement
      * of the source (G 10.2, E-21, 9-14; Database Error Messages 19,
      * 72-14).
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
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS216'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS216 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS216 VALUES (1, ''p'')' END-EXEC.
           CALL "PS216B".
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL SELECT COUNT(*) INTO :ROWCNT FROM CBL_PS216
             END-EXEC.
           MOVE ROWCNT TO E1.
           DISPLAY "rows" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS216 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PS216B.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL PREPARE S1 FROM
             'INSERT INTO CBL_PS216 VALUES (Q, ''p'')' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXIT PROGRAM.
       END PROGRAM PS216B.
       END PROGRAM PST216.
