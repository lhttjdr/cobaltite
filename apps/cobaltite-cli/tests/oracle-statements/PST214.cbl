       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST214.
      * PST214: a cursor AT a connection for a statement without DECLARE
      * STATEMENT, no default connection; then with it. Expected:
      * PREPARE is at the default connection: ORA-01012, and OPEN is
      * ORA-01003; with AT of DECLARE STATEMENT 0, 0 (Programmer's Guide
      * 10.2, 9-21, 3-6; Database Error Messages 19, 72-14, 72-15).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 N PIC S9(4) COMP.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL DECLARE DB1 DATABASE END-EXEC.
           EXEC SQL AT DB1 CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL PREPARE S1 FROM 'SELECT 1 FROM DUAL' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL AT DB1 DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL AT DB1 DECLARE S2 STATEMENT END-EXEC.
           EXEC SQL PREPARE S2 FROM 'SELECT 1 FROM DUAL' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "prepare" E1.
           EXEC SQL DECLARE C2 CURSOR FOR S2 END-EXEC.
           EXEC SQL OPEN C2 END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "open" E1.
           EXEC SQL CLOSE C2 END-EXEC.
           EXEC SQL AT DB1 COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
