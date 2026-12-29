       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST262.
      * PST262: a dynamic block which gives a place-holder two values
      * at two appearances, with one host variable for both. Expected:
      * refused before it runs (USQ125): no page says which value the
      * host variable gets (Programmer's Guide 10.2, 9-22;
      * docs/evidence/README.md, "Pro\*COBOL: another number of host
      * variables").
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 A PIC S9(4) COMP VALUE 5.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL PREPARE S1 FROM 'BEGIN :P := 1; :P := 2; END;'
             END-EXEC.
           DISPLAY "before".
           EXEC SQL EXECUTE S1 USING :A, :A END-EXEC.
           DISPLAY "after".
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
