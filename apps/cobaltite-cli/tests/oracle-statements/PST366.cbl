       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST366.
      * PST366: GRANT READ ON DIRECTORY of a directory which is not
      * there.
      * Expected: it goes to the database, which gives ORA-22930,
      * "directory does not exist" (Programmer's Guide 10.2, ch. 13;
      * Database Error Messages 19, ORA-22930).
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
             'DROP TABLE CBL_PS366'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS366 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           EXEC SQL GRANT READ ON DIRECTORY "Cbl_ps366" TO PUBLIC
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "grant" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS366 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
