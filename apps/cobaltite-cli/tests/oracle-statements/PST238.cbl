       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST238.
      * PST238: a place-holder which the block writes at one appearance
      * and reads at the other, with two host variables. Expected: the
      * host variable of the appearance which is written gets the value,
      * the other keeps its own (Programmer's Guide 10.2, 9-22).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 A PIC S9(4) COMP VALUE 5.
       01 B PIC S9(4) COMP VALUE 6.
       01 C PIC S9(4) COMP VALUE 7.
       01 D PIC S9(4) COMP VALUE 8.
       01 TXT PIC X(150).
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS238'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS238 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL PREPARE S1 FROM 'BEGIN :P := 40 + :P; END;'
             END-EXEC.
           EXEC SQL EXECUTE S1 USING :A, :B END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           MOVE A TO E1.
           DISPLAY "written" E1.
           MOVE B TO E1.
           DISPLAY "read" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS238 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
