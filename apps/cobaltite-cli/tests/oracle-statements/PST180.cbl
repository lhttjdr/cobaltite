       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST180.
      * PST180: PREPARE of a block which calls a procedure that is not
      * there, without and with a place-holder. Expected: ORA-06550 at
      * PREPARE; with a place-holder at EXECUTE, as the parse does not
      * tell it (Programmer's Guide 10.2, 9-14; measured on Oracle
      * Database Free 23.26: docs/evidence/README.md, "Pro\*COBOL: what
      * PREPARE does at the database").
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
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL PREPARE S1 FROM 'BEGIN CBL_PS_NOP; END;' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "without" E1.
           EXEC SQL PREPARE S2 FROM 'BEGIN CBL_PS_NOP(:A); END;'
             END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "with" E1.
           MOVE 1 TO N.
           EXEC SQL EXECUTE S2 USING :N END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "execute" E1.
           EXEC SQL PREPARE S3 FROM 'BEGIN X := ; END;' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "syntax" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
