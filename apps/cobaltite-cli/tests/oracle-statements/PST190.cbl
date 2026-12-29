       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST190.
      * PST190: the same with --unspecified USQ120=measured, then
      * EXECUTE. Expected: SQLWARN5 at PREPARE; EXECUTE is 0 without it
      * (Programmer's Guide 10.2, 6-16, 8-9; Precompilers 1.8, ch. 10;
      * Pro*COBOL 8.0.3, ch. 11).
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
           MOVE SPACES TO TXT.
           STRING "CREATE OR REPLACE PROCEDURE CBL_PS190P AS BE"
             "GIN X; END;"
             DELIMITED BY SIZE INTO TXT.
           EXEC SQL PREPARE S1 FROM :TXT END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           DISPLAY "warning " SQLWARN5.
           EXEC SQL EXECUTE S1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           DISPLAY "warning " SQLWARN5.
           EXEC SQL DROP PROCEDURE CBL_PS190P END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "drop" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
