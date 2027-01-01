       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAUNSAFENULLEXIT.
      * Pro*COBOL with a database: a NULL without an indicator with
      * UNSAFE_NULL=YES leaves the item "undefined" (10.2, 5-4), so it
      * is not the exit status of the run. ONI-045 of
      * design/cases/openesql-null.tsv.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5 VALUE 3.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 N7 PIC S9(9) COMP-5 VALUE 7.
       01 C-ED PIC -(6)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL SELECT NULL INTO :N7 FROM DUAL END-EXEC.
           MOVE SQLCODE TO C-ED.
           DISPLAY "# " C-ED.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           GOBACK RETURNING N7.
