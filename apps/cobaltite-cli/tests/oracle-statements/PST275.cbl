       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST275.
      * PST275: a dynamic block whose text gives a place-holder a value
      * at two appearances, with one host variable for both, an INSERT
      * and a COMMIT. Expected: refused before the block runs (USQ125),
      * so that there is no row (Programmer's Guide 10.2, 9-22).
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
             'DROP TABLE CBL_PS275'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS275 (K NUMBER, V NUMBER)
             END-EXEC.
           MOVE SPACES TO TXT.
           STRING
             "BEGIN INSERT INTO CBL_PS275 VALUES (1, 1);"
             " COMMIT; :P := 1; :P := 2; END;"
             DELIMITED BY SIZE INTO TXT.
           EXEC SQL PREPARE S1 FROM :TXT END-EXEC.
           DISPLAY "before".
           EXEC SQL EXECUTE S1 USING :A, :A END-EXEC.
           DISPLAY "after".
           EXEC SQL COMMIT END-EXEC.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS275 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
