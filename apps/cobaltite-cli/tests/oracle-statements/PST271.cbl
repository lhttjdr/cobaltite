       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST271.
      * PST271: a call in a dynamic block with a parameter IN and one
      * OUT, and one host variable for both. Expected: the value of the
      * one OUT, as the other gives none (Programmer's Guide 10.2,
      * 9-22, 6-14).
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
           MOVE SPACES TO TXT.
           STRING
             "DECLARE PROCEDURE P(X NUMBER, Y OUT NUMBER) IS"
             " BEGIN Y := X + 1; END; BEGIN P(:A, :A); END;"
             DELIMITED BY SIZE INTO TXT.
           EXEC SQL PREPARE S1 FROM :TXT END-EXEC.
           EXEC SQL EXECUTE S1 USING :A, :A END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           MOVE A TO E1.
           DISPLAY "written" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
