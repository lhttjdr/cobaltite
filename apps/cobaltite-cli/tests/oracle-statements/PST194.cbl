       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST194.
      * PST194: the example of docs/using/input/databases.md: SQLCODE is
      * looked at after PREPARE. Expected: the program shows that the
      * text is not prepared (Programmer's Guide 10.2, 9-14).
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
           EXEC SQL PREPARE S1 FROM
             'DELETE FROM NO_SUCH_TABLE' END-EXEC.
           IF SQLCODE < 0
             DISPLAY "not prepared"
           ELSE
             EXEC SQL EXECUTE S1 END-EXEC
           END-IF.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
