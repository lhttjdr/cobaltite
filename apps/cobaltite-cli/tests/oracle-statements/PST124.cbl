       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST124.
      * PST124: a wrong password, a statement without a connection, then
      * the right password. Expected: -1017, -1012, 0; the program goes
      * on (G 10.2, 3-4; Database Error Messages 19, 72-15 (ORA-01012),
      * 72-16 (ORA-01017)).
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
           MOVE "WRONG" TO PWD.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "wrong" E1.
           EXEC SQL SELECT 1 INTO :N FROM DUAL END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "select" E1.
           MOVE "COBALTITE" TO PWD.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "right" E1.
           EXEC SQL SELECT 1 INTO :N FROM DUAL END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "select" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
