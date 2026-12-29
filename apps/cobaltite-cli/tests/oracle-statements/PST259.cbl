       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST259.
      * PST259: WHENEVER SQLERROR and SQLERRMC with an error of a
      * descriptor. Expected: the handler runs; SQLERRMC has the message
      * (Database Error Messages 19, 154-7; Programmer's Guide 10.2,
      * 8-8, 8-12).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 CNT PIC S9(9) COMP VALUE 1.
       01 VAL PIC S9(9) COMP VALUE 1.
       01 NUL PIC S9(9) COMP VALUE 0.
       01 NEG PIC S9(9) COMP VALUE -1.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL WHENEVER SQLERROR GO TO HANDLER END-EXEC.
           EXEC SQL GET DESCRIPTOR 'no' :VAL = COUNT END-EXEC.
           DISPLAY "not here".
           GO TO FINISH.
           HANDLER.
           EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "handler" E1.
           DISPLAY SQLERRMC(1:9).
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
