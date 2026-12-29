       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST279.
      * PST279: a call in an autonomous dynamic block with a parameter
      * IN and one OUT, both PL/SQL tables, and one host table for both.
      * Expected: the values of the one OUT, as output values are
      * assigned to output host variables (Programmer's Guide 10.2,
      * 6-14, 9-22). Only a block which is not nested is autonomous
      * (PL/SQL Language Reference 19, "AUTONOMOUS_TRANSACTION Pragma").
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
           MOVE SPACES TO TXT.
           STRING
             "DECLARE PRAGMA AUTONOMOUS_TRANSACTION;"
             " PROCEDURE P(X DBMS_SQL.NUMBER_TABLE,"
             " Y OUT DBMS_SQL.NUMBER_TABLE) IS BEGIN"
             " FOR I IN 1 .. X.COUNT LOOP Y(I) := X(I) + 1;"
             " END LOOP; END; BEGIN P(:T, :T); COMMIT; END;"
             DELIMITED BY SIZE INTO TXT.
           EXEC SQL PREPARE S1 FROM :TXT END-EXEC.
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
