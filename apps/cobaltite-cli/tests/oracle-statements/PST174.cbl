       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST174.
      * PST174: a text which a PL/SQL block gives, longer than its PIC
      * X, with an indicator. Expected: refused where it runs: 6-2 has
      * it cut with its length in the indicator, Oracle Database Free
      * gives ORA-06502 for a CHARF (G 10.2, 6-2; measured:
      * apps/cobaltite-cli/tests/oracle.rs,
      * a_longer_value_for_a_charf_table_in_a_block_usq051).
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
       01 X PIC X(3) VALUE SPACES.
       01 IX PIC S9(4) COMP VALUE 0.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN :X:IX := 'abcdef'; END; END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
