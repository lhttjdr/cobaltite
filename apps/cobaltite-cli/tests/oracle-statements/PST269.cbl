       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST269.
      * PST269: a dynamic block with PL/SQL tables, one host table
      * given for a place-holder which it writes and one which it only
      * reads. Expected: the elements which the block writes
      * (Programmer's Guide 10.2, 6-13, 6-14, 9-22).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 TAB PIC S9(9) COMP OCCURS 2.
       01 DIM PIC S9(9) COMP VALUE 2.
       01 TXT PIC X(300).
           EXEC SQL ARRAYLEN TAB (DIM) EXECUTE END-EXEC.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE 5 TO TAB (1).
           MOVE 6 TO TAB (2).
           EXEC SQL PREPARE S1 FROM 'BEGIN :P(1) := :P(1) + 1; END;'
             END-EXEC.
           DISPLAY "before".
           EXEC SQL EXECUTE S1 USING :TAB, :TAB END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           MOVE TAB (1) TO E1.
           DISPLAY "first" E1.
           MOVE TAB (2) TO E1.
           DISPLAY "second" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
