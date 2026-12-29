       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST272.
      * PST272: a call in a dynamic block with two parameters OUT which
      * get different values, one host variable for both, and an INSERT.
      * Expected: refused after the block (USQ125), which says so; the
      * row is rolled back, as the program ends without COMMIT
      * (Programmer's Guide 10.2, 9-22, 3-14).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 A PIC S9(4) COMP VALUE 5.
       01 TXT PIC X(300).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS272'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS272 (K NUMBER, V NUMBER)
             END-EXEC.
           MOVE SPACES TO TXT.
           STRING
             "DECLARE PROCEDURE P(X OUT NUMBER, Y OUT NUMBER) IS"
             " BEGIN X := 1; Y := 2; END; BEGIN"
             " INSERT INTO CBL_PS272 VALUES (1, 1);"
             " P(:A, :A); END;"
             DELIMITED BY SIZE INTO TXT.
           EXEC SQL PREPARE S1 FROM :TXT END-EXEC.
           DISPLAY "before".
           EXEC SQL EXECUTE S1 USING :A, :A END-EXEC.
           DISPLAY "after".
           EXEC SQL COMMIT END-EXEC.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS272 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
