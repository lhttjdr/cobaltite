       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST233.
      * PST233: AT a host variable whose name no DECLARE DATABASE has,
      * and AT a name declared in lower case. Expected: both are taken:
      * only an identifier has to be declared (Programmer's Guide 10.2,
      * 3-5, 3-7, E-19).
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
       01 DBV PIC X(3) VALUE "DBX".
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD AT :DBV END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "variable" E1.
           EXEC SQL DECLARE db7 DATABASE END-EXEC.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD AT DB7 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "name" E1.
           EXEC SQL AT :DBV COMMIT WORK RELEASE END-EXEC.
           EXEC SQL AT DB7 COMMIT WORK RELEASE END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "released" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
