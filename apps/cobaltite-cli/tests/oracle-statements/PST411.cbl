       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST411.
      * PST411: labeled dynamic PL/SQL texts with a connection:
      * SQLERRD(3) after them is 1, as for unlabeled texts.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 N PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 R PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE IMMEDIATE '<<L>> BEGIN NULL; END;' END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "code" E1.
           MOVE SQLERRD(3) TO R.
           DISPLAY "rows" R.
           EXEC SQL PREPARE S FROM '<<L>> BEGIN NULL; END;' END-EXEC.
           EXEC SQL EXECUTE S END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "code" E1.
           MOVE SQLERRD(3) TO R.
           DISPLAY "rows" R.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
